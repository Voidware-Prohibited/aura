//! Boot Axum + Leptos for the authenticated-dashboard host alongside the Aura mTLS gRPC Control Plane.

#[cfg(feature = "ssr")]
mod ssr_main {
    use anyhow::{Context, Result};
    use aura::{
        entities::node_certificate,
        grpc::{
            pipeline::NodeDispatcher,
            rotation::{handle_certificate_rotation, PeerCertIdentity},
        },
        proto::{
            control_plane_server::{ControlPlane, ControlPlaneServer},
            node_frame, CommandAck, ControlCommand, ControlFrame, EnrollNodeRequest,
            EnrollNodeResponse, NodeFrame,
        },
        security::{
            ca::{
                InternalCaService, OID_CLUSTER_ID, OID_ENROLLED_BY, OID_NODE_ID, OID_SCOPE,
            },
            verifier::{decode_der_utf8_string, AuraMtlsVerifier, CrlState},
        },
        server::{
            batcher::AddressBatcher,
            bootstrap::init_admin_bootstrap,
            oauth::oauth_routes,
            scheduler::start_heartbeat_loop,
        },
        shell,
        tls::web_tls::{PublicWebTlsManager, WebTlsMode},
        App,
    };
    use axum::{
        body::Body,
        extract::Request as AxumRequest,
        http::{header, StatusCode},
        response::IntoResponse,
        routing::{any, get},
        Router,
    };
    use hyper_util::{
        rt::{TokioExecutor, TokioIo},
        server::conn::auto::Builder as HttpConnBuilder,
    };
    use leptos::config::get_configuration;
    use leptos::context::provide_context;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use migration::Migrator;
    use orbital_theme::{
        default_first_paint_baseline_css, BASELINE_STYLESHEET_FILENAME, ROOT_THEME_SCOPE_ID,
    };
    use rustls::{
        crypto::ring::default_provider,
        pki_types::{CertificateDer, PrivateKeyDer},
        ServerConfig,
    };
    use sea_orm::{Database, DatabaseConnection};
    use sea_orm_migration::{MigrationTrait, MigratorTrait};
    use std::{
        fs::File,
        io::BufReader,
        net::SocketAddr,
        path::{Path, PathBuf},
        pin::Pin,
        sync::{Arc, RwLock},
        task::{Context as TaskContext, Poll},
    };
    use tokio::{
        io::{AsyncRead, AsyncWrite, ReadBuf},
        net::{TcpListener, TcpStream},
        sync::mpsc,
    };
    use tokio_rustls::{server::TlsStream, TlsAcceptor};
    use tokio_stream::{wrappers::ReceiverStream, Stream, StreamExt};
    use tonic::{
        service::Interceptor,
        transport::{server::Connected, Channel, Endpoint, Server as TonicServer, Uri},
        Request, Response, Status, Streaming,
    };
    use tower::{service_fn, Service, ServiceExt};
    use tower_http::services::{ServeDir, ServeFile};
    use x509_parser::{der_parser::oid::Oid, prelude::*};

    async fn orbital_baseline_css() -> impl IntoResponse {
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
            default_first_paint_baseline_css(ROOT_THEME_SCOPE_ID),
        )
    }

    // =========================================================================
    // 1. Peer Certificate Identity Interceptor (x509-parser + Tonic Extensions)
    // =========================================================================
    #[derive(Clone)]
    pub struct MtlsPeerInterceptor;

    impl Interceptor for MtlsPeerInterceptor {
        fn call(&mut self, mut req: Request<()>) -> Result<Request<()>, Status> {
            let peer_certs = req
                .peer_certs()
                .ok_or_else(|| Status::unauthenticated("Missing mTLS client certificate"))?;

            let leaf_der = peer_certs
                .first()
                .ok_or_else(|| Status::unauthenticated("Empty client certificate chain"))?;

            let (_, cert) = X509Certificate::from_der(leaf_der.as_ref())
                .map_err(|_| Status::unauthenticated("Malformed X.509 client certificate"))?;

            let cert_serial = hex::encode(cert.raw_serial());

            let node_hostname = cert
                .subject_alternative_name()
                .ok()
                .flatten()
                .and_then(|san| {
                    san.value.general_names.iter().find_map(|gn| match gn {
                        GeneralName::DNSName(dns) => Some(dns.to_string()),
                        _ => None,
                    })
                })
                .unwrap_or_else(|| "unknown-host".to_string());

            let node_id = extract_utf8_oid(&cert, OID_NODE_ID)
                .ok_or_else(|| Status::unauthenticated("Missing node_id OID extension"))?;
            let cluster_id =
                extract_utf8_oid(&cert, OID_CLUSTER_ID).unwrap_or_else(|| "default".to_string());
            let _enrolled_by =
                extract_utf8_oid(&cert, OID_ENROLLED_BY).unwrap_or_else(|| "unknown".to_string());
            let scope =
                extract_utf8_oid(&cert, OID_SCOPE).unwrap_or_else(|| "game-node".to_string());

            req.extensions_mut().insert(PeerCertIdentity {
                cert_serial,
                node_id,
                node_hostname,
                cluster_id,
                scope,
            });

            Ok(req)
        }
    }

    fn extract_utf8_oid(cert: &X509Certificate<'_>, oid_arc: &[u64]) -> Option<String> {
        let target_oid = Oid::from(oid_arc).ok()?;
        for ext in cert.extensions() {
            if ext.oid == target_oid {
                if let Some(val) = decode_der_utf8_string(ext.value) {
                    return Some(val);
                }
            }
        }
        None
    }

    // =========================================================================
    // 2. Tonic mTLS ControlPlane Service Implementation
    // =========================================================================
    pub struct AuraControlPlaneService {
        pub ca: Arc<InternalCaService>,
        pub crl: Arc<RwLock<CrlState>>,
        pub db: DatabaseConnection,
        pub dispatcher: Arc<NodeDispatcher>,
        pub outbound_mtls_cfg: Arc<rustls::ClientConfig>,
    }

    #[tonic::async_trait]
    impl ControlPlane for AuraControlPlaneService {
        async fn enroll_node(
            &self,
            _request: Request<EnrollNodeRequest>,
        ) -> Result<Response<EnrollNodeResponse>, Status> {
            Err(Status::unimplemented(
                "EnrollNode is initiated outbound from Control Plane to Bootstrap Node",
            ))
        }

        async fn dispatch_control_command(
            &self,
            request: Request<ControlCommand>,
        ) -> Result<Response<CommandAck>, Status> {
            let peer = request
                .extensions()
                .get::<PeerCertIdentity>()
                .cloned()
                .ok_or_else(|| Status::unauthenticated("Missing peer certificate identity"))?;

            let cmd = request.into_inner();
            log::info!(
                "Control command {} ({}) acknowledged by node {}",
                cmd.command_id,
                cmd.action,
                peer.node_id
            );

            Ok(Response::new(CommandAck {
                command_id: cmd.command_id,
                accepted: true,
                error: String::new(),
            }))
        }

        type ControlStreamStream = ReceiverStream<Result<ControlFrame, Status>>;

        async fn control_stream(
            &self,
            request: Request<Streaming<NodeFrame>>,
        ) -> Result<Response<Self::ControlStreamStream>, Status> {
            let peer = request
                .extensions()
                .get::<PeerCertIdentity>()
                .cloned()
                .ok_or_else(|| Status::unauthenticated("Missing peer certificate identity"))?;

            let remote_addr = request.remote_addr();
            let mut inbound_stream = request.into_inner();
            let (tx, rx) = mpsc::channel::<Result<ControlFrame, Status>>(128);

            if let Some(addr) = remote_addr {
                if let Ok(unary_channel) = build_node_unary_channel(
                    addr.ip().to_string(),
                    8443,
                    self.outbound_mtls_cfg.clone(),
                )
                    .await
                {
                    self.dispatcher
                        .register_node(peer.node_id.clone(), tx.clone(), unary_channel);
                }
            }

            let ca = self.ca.clone();
            let crl = self.crl.clone();
            let db = self.db.clone();

            tokio::spawn(async move {
                while let Some(frame_res) = inbound_stream.next().await {
                    match frame_res {
                        Ok(NodeFrame {
                               payload: Some(node_frame::Payload::TelemetryBatch(batch)),
                           }) => {
                            log::debug!(
                                "Ingested {} telemetry events from {}",
                                batch.events.len(),
                                peer.node_id
                            );
                        }
                        Ok(NodeFrame {
                               payload: Some(node_frame::Payload::RenewCert(renew_req)),
                           }) => {
                            let response_frame =
                                handle_certificate_rotation(renew_req, &peer, &crl, &ca, &db).await;
                            if tx.send(response_frame).await.is_err() {
                                break;
                            }
                        }
                        Ok(NodeFrame { payload: None }) => {}
                        Err(err) => {
                            log::warn!("Control stream closed for {}: {}", peer.node_id, err);
                            break;
                        }
                    }
                }
            });

            Ok(Response::new(ReceiverStream::new(rx)))
        }
    }

    async fn build_node_unary_channel(
        host: String,
        port: u16,
        client_cfg: Arc<rustls::ClientConfig>,
    ) -> Result<Channel> {
        let connector = tokio_rustls::TlsConnector::from(client_cfg);
        let endpoint = Endpoint::try_from(format!("http://{}:{}", host, port))?;

        let channel = endpoint
            .connect_with_connector(service_fn(move |_: Uri| {
                let connector = connector.clone();
                let addr = format!("{}:{}", host, port);
                let sni_host = host.clone();
                async move {
                    let tcp = TcpStream::connect(&addr).await?;
                    let server_name = rustls::pki_types::ServerName::try_from(sni_host)
                        .unwrap_or_else(|_| {
                            rustls::pki_types::ServerName::try_from("aura-node.internal").unwrap()
                        });
                    let tls = connector.connect(server_name, tcp).await?;
                    Ok::<_, std::io::Error>(TokioIo::new(tls))
                }
            }))
            .await?;
        Ok(channel)
    }

    // =========================================================================
    // 3. Custom Tonic mTLS Incoming Stream (Exposes peer_certs())
    // =========================================================================
    #[derive(Clone)]
    pub struct MtlsConnectInfo {
        pub remote_addr: Option<SocketAddr>,
        pub peer_certs: Arc<Vec<CertificateDer<'static>>>,
    }

    pub struct MtlsIncoming {
        listener: TcpListener,
        acceptor: TlsAcceptor,
        inflight: tokio::task::JoinSet<std::io::Result<MtlsStream>>,
    }

    pub struct MtlsStream(TlsStream<TcpStream>);

    impl Connected for MtlsStream {
        type ConnectInfo = MtlsConnectInfo;

        fn connect_info(&self) -> Self::ConnectInfo {
            let (tcp, tls_session) = self.0.get_ref();
            let remote_addr = tcp.peer_addr().ok();
            let certs = tls_session
                .peer_certificates()
                .map(|c| c.iter().cloned().map(|cert| cert.into_owned()).collect())
                .unwrap_or_default();
            MtlsConnectInfo {
                remote_addr,
                peer_certs: Arc::new(certs),
            }
        }
    }

    impl AsyncRead for MtlsStream {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut TaskContext<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<std::io::Result<()>> {
            Pin::new(&mut self.0).poll_read(cx, buf)
        }
    }

    impl AsyncWrite for MtlsStream {
        fn poll_write(
            mut self: Pin<&mut Self>,
            cx: &mut TaskContext<'_>,
            buf: &[u8],
        ) -> Poll<std::io::Result<usize>> {
            Pin::new(&mut self.0).poll_write(cx, buf)
        }

        fn poll_flush(
            mut self: Pin<&mut Self>,
            cx: &mut TaskContext<'_>,
        ) -> Poll<std::io::Result<()>> {
            Pin::new(&mut self.0).poll_flush(cx)
        }

        fn poll_shutdown(
            mut self: Pin<&mut Self>,
            cx: &mut TaskContext<'_>,
        ) -> Poll<std::io::Result<()>> {
            Pin::new(&mut self.0).poll_shutdown(cx)
        }
    }

    impl Stream for MtlsIncoming {
        type Item = std::io::Result<MtlsStream>;

        fn poll_next(
            mut self: Pin<&mut Self>,
            cx: &mut TaskContext<'_>,
        ) -> Poll<Option<Self::Item>> {
            loop {
                match self.listener.poll_accept(cx) {
                    Poll::Ready(Ok((tcp, _))) => {
                        let acceptor = self.acceptor.clone();
                        self.inflight.spawn(async move {
                            let tls = acceptor.accept(tcp).await?;
                            Ok(MtlsStream(tls))
                        });
                    }
                    Poll::Ready(Err(e)) => return Poll::Ready(Some(Err(e))),
                    Poll::Pending => break,
                }
            }

            while let Poll::Ready(Some(join_res)) = self.inflight.poll_join_next(cx) {
                if let Ok(Ok(stream)) = join_res {
                    return Poll::Ready(Some(Ok(stream)));
                }
            }

            Poll::Pending
        }
    }

    // =========================================================================
    // 4. Internal mTLS Server & Client Config Builders
    // =========================================================================
    fn build_internal_grpc_tls(
        ca: &InternalCaService,
        crl: Arc<RwLock<CrlState>>,
        data_dir: &Path,
    ) -> Result<(Arc<ServerConfig>, Arc<rustls::ClientConfig>)> {
        let cp_crt_path = data_dir.join("control-plane.crt");
        let cp_key_path = data_dir.join("control-plane.key");

        if !cp_crt_path.exists() || !cp_key_path.exists() {
            let kp = rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519)?;
            let mut csr_params =
                rcgen::CertificateParams::new(vec!["aura-control-plane".into()])?;
            csr_params
                .distinguished_name
                .push(rcgen::DnType::CommonName, "aura-control-plane");
            let csr = csr_params.serialize_request(&kp)?;
            let bundle = ca.sign_node_csr(
                &csr.pem()?,
                aura::security::ca::CertMetadata {
                    node_id: "control-plane".into(),
                    node_hostname: "aura-control-plane".into(),
                    cluster_id: "root".into(),
                    enrolled_by_user_id: "system-bootstrap".into(),
                    scope: "control-plane".into(),
                },
            )?;
            std::fs::write(&cp_crt_path, &bundle.node_crt_pem)?;
            std::fs::write(&cp_key_path, kp.serialize_pem())?;
        }

        let certs: Vec<CertificateDer<'static>> =
            rustls_pemfile::certs(&mut BufReader::new(File::open(&cp_crt_path)?))
                .collect::<Result<_, _>>()?;
        let key: PrivateKeyDer<'static> =
            rustls_pemfile::private_key(&mut BufReader::new(File::open(&cp_key_path)?))?
                .context("Missing control-plane.key")?;

        let ca_der = CertificateDer::from(ca.ca_der());
        let verifier = Arc::new(AuraMtlsVerifier::new(ca_der, crl)?);

        let mut server_cfg = ServerConfig::builder_with_provider(Arc::new(default_provider()))
            .with_safe_default_protocol_versions()?
            .with_client_cert_verifier(verifier.clone())
            .with_single_cert(certs.clone(), key.clone_key())?;
        server_cfg.alpn_protocols = vec![b"h2".to_vec()];

        let mut client_cfg = rustls::ClientConfig::builder_with_provider(Arc::new(default_provider()))
            .with_safe_default_protocol_versions()?
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_client_auth_cert(certs, key)?;
        client_cfg.alpn_protocols = vec![b"h2".to_vec()];

        Ok((Arc::new(server_cfg), Arc::new(client_cfg)))
    }

    // =========================================================================
    // 5. Public Web TLS Server Loop (Reads ArcSwap per incoming TLS handshake)
    // =========================================================================
    use hyper_util::service::TowerToHyperService;

    async fn run_public_web_tls_server(
        addr: SocketAddr,
        tls_mgr: Arc<PublicWebTlsManager>,
        router: Router,
    ) -> Result<()> {
        let listener = TcpListener::bind(addr).await?;
        log::info!("authenticated-dashboard (TLS) listening on https://{addr}");

        loop {
            let (tcp, _) = listener.accept().await?;
            let current_tls_cfg = tls_mgr.active_config.load_full();
            let acceptor = TlsAcceptor::from(current_tls_cfg);
            let app = router.clone();

            tokio::spawn(async move {
                let Ok(tls_stream) = acceptor.accept(tcp).await else {
                    return;
                };
                let io = TokioIo::new(tls_stream);
                let hyper_service = TowerToHyperService::new(app.map_request(|req: AxumRequest<hyper::body::Incoming>| {
                    req.map(Body::new)
                }));
                let _ = HttpConnBuilder::new(TokioExecutor::new())
                    .serve_connection_with_upgrades(io, hyper_service)
                    .await;
            });
        }
    }

    // =========================================================================
    // 6. Main Server Entrypoint
    // =========================================================================
    pub async fn async_main() {
        let _ = dotenvy::dotenv();
        let _ = default_provider().install_default();

        simple_logger::init_with_level(log::Level::Info).expect("logger");
        any_spawner::Executor::init_tokio().expect("tokio executor");

        // Ensure public/ exists and write the Orbital baseline CSS file on server startup
        let _ = std::fs::create_dir_all("public");
        let css = default_first_paint_baseline_css(ROOT_THEME_SCOPE_ID);
        std::fs::write(format!("public/{BASELINE_STYLESHEET_FILENAME}"), css)
            .expect("failed to write orbital baseline css");

        let conf = get_configuration(None).expect("leptos config");
        let leptos_options = conf.leptos_options;
        let addr = leptos_options.site_addr;
        let routes = generate_route_list(App);

        let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let db = Database::connect(&db_url)
            .await
            .expect("Failed to connect to database");

        // Run workspace migrations + node_certificates ledger migration
        Migrator::up(&db, None)
            .await
            .expect("Failed to run database migrations");
        node_certificate::Migration
            .up(&sea_orm_migration::SchemaManager::new(&db))
            .await
            .expect("Failed to run node_certificates migration");
        aura::entities::enrolled_node::Migration
            .up(&sea_orm_migration::SchemaManager::new(&db))
            .await
            .expect("Failed to run enrolled_nodes migration");

        init_admin_bootstrap(&db).await;

        // Initialize address batcher & heartbeat scheduler
        let batcher = AddressBatcher::new();
        tokio::spawn(start_heartbeat_loop(batcher.clone(), db.clone()));

        // Initialize Internal Root CA, CRL & Outbound Micro-Batching NodeDispatcher
        let data_dir = PathBuf::from(
            std::env::var("AURA_DATA_DIR").unwrap_or_else(|_| "./data".to_string()),
        );
        std::fs::create_dir_all(&data_dir).expect("create data dir");

        let ca = Arc::new(
            InternalCaService::load_or_init(&data_dir).expect("init internal root CA"),
        );
        let crl = CrlState::hydrate_from_db(&db)
            .await
            .expect("hydrate CRL state");
        let dispatcher = Arc::new(NodeDispatcher::default());

        let (grpc_server_tls, grpc_client_tls) =
            build_internal_grpc_tls(&ca, crl.clone(), &data_dir)
                .expect("build internal mTLS config");
        let web_tls_mgr = Arc::new(
            PublicWebTlsManager::init(WebTlsMode::SelfSignedFallback)
                .expect("init public web TLS manager"),
        );

        // Context clones for server functions, routes, and fallback
        let db_for_server_fns = db.clone();
        let batcher_server_fns = batcher.clone();
        let ca_server_fns = ca.clone();
        let crl_server_fns = crl.clone();
        let disp_server_fns = dispatcher.clone();

        let db_for_routes = db.clone();
        let batcher_routes = batcher.clone();
        let ca_routes = ca.clone();
        let crl_routes = crl.clone();
        let disp_routes = dispatcher.clone();

        let db_fallback = db.clone();
        let batcher_fallback = batcher.clone();
        let ca_fallback = ca.clone();
        let crl_fallback = crl.clone();
        let disp_fallback = dispatcher.clone();

        let site_root = PathBuf::from(leptos_options.site_root.as_ref());
        let pkg_dir = site_root.join(leptos_options.site_pkg_dir.as_ref());
        let fonts_dir = site_root.join("fonts");
        let public_dir = site_root.join("public");
        let main_css_path = format!("{}/pkg/aura.css", leptos_options.site_root);

        let app = Router::new()
            .merge(oauth_routes(db.clone()))
            .route(
                "/api/{*fn_name}",
                any(move |req| {
                    let db = db_for_server_fns.clone();
                    let batcher = batcher_server_fns.clone();
                    let ca = ca_server_fns.clone();
                    let crl = crl_server_fns.clone();
                    let dispatcher = disp_server_fns.clone();
                    leptos_axum::handle_server_fns_with_context(
                        move || {
                            provide_context(db.clone());
                            provide_context(batcher.clone());
                            provide_context(ca.clone());
                            provide_context(crl.clone());
                            provide_context(dispatcher.clone());
                        },
                        req,
                    )
                }),
            )
            .route_service("/main.css", ServeFile::new(main_css_path))
            .route("/orbital-theme-baseline.css", get(orbital_baseline_css))
            .nest_service("/pkg", ServeDir::new(pkg_dir))
            .nest_service("/fonts", ServeDir::new(fonts_dir))
            .nest_service("/public", ServeDir::new(public_dir))
            .leptos_routes_with_context(
                &leptos_options,
                routes,
                move || {
                    provide_context(db_for_routes.clone());
                    provide_context(batcher_routes.clone());
                    provide_context(ca_routes.clone());
                    provide_context(crl_routes.clone());
                    provide_context(disp_routes.clone());
                },
                {
                    let leptos_options = leptos_options.clone();
                    move || shell(leptos_options.clone())
                },
            )
            .fallback(leptos_axum::file_and_error_handler_with_context(
                move || {
                    provide_context(db_fallback.clone());
                    provide_context(batcher_fallback.clone());
                    provide_context(ca_fallback.clone());
                    provide_context(crl_fallback.clone());
                    provide_context(disp_fallback.clone());
                },
                shell,
            ))
            .with_state(leptos_options);

        // Bind Internal mTLS gRPC Control Plane on dedicated port 8443
        let grpc_addr: SocketAddr = std::env::var("AURA_GRPC_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:8443".to_string())
            .parse()
            .expect("valid AURA_GRPC_ADDR");
        let grpc_listener = TcpListener::bind(grpc_addr)
            .await
            .expect("bind internal mTLS gRPC listener");
        let grpc_incoming = MtlsIncoming {
            listener: grpc_listener,
            acceptor: TlsAcceptor::from(grpc_server_tls),
            inflight: tokio::task::JoinSet::new(),
        };

        let control_service = AuraControlPlaneService {
            ca,
            crl,
            db,
            dispatcher,
            outbound_mtls_cfg: grpc_client_tls,
        };

        let grpc_svc = ControlPlaneServer::with_interceptor(control_service, MtlsPeerInterceptor);
        log::info!("Internal mTLS gRPC Control Plane listening on https://{grpc_addr}");

        // Optional dedicated Public Web TLS port (e.g., 8444 or 443) alongside Leptos site_addr
        let web_tls_addr: SocketAddr = std::env::var("AURA_WEB_TLS_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:8444".to_string())
            .parse()
            .expect("valid AURA_WEB_TLS_ADDR");

        let http_listener = TcpListener::bind(&addr)
            .await
            .expect("bind authenticated-dashboard HTTP");
        log::info!("authenticated-dashboard (HTTP) listening on http://{addr}");

        tokio::try_join!(
            async {
                TonicServer::builder()
                    .add_service(grpc_svc)
                    .serve_with_incoming(grpc_incoming)
                    .await
                    .map_err(anyhow::Error::from)
            },
            run_public_web_tls_server(web_tls_addr, web_tls_mgr, app.clone()),
            async {
                axum::serve(http_listener, app.into_make_service())
                    .await
                    .map_err(anyhow::Error::from)
            },
        )
            .expect("server task failed");
    }
}

#[cfg(feature = "ssr")]
fn main() {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(8 * 1024 * 1024) // Increase worker stack from 2 MB to 8 MB
        .build()
        .expect("Failed to build Tokio runtime")
        .block_on(ssr_main::async_main());
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}
