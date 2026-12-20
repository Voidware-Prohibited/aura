#[cfg(feature = "ssr")]
use anyhow::Result;
#[cfg(feature = "ssr")]
use arc_swap::ArcSwap;
#[cfg(feature = "ssr")]
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
#[cfg(feature = "ssr")]
use rcgen::generate_simple_self_signed;
#[cfg(feature = "ssr")]
use rustls::{
    crypto::ring::default_provider,
    pki_types::{CertificateDer, PrivateKeyDer},
    ServerConfig,
};
#[cfg(feature = "ssr")]
use rustls_acme::{caches::DirCache, AcmeConfig};
#[cfg(feature = "ssr")]
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
#[cfg(feature = "ssr")]
use tokio_stream::StreamExt;

#[derive(Clone, Debug)]
pub enum WebTlsMode {
    AutoHttps {
        domain: String,
        contact_email: String,
        cache_dir: PathBuf,
    },
    CustomCerts {
        fullchain_path: PathBuf,
        privkey_path: PathBuf,
    },
    SelfSignedFallback,
}

#[cfg(feature = "ssr")]
pub struct PublicWebTlsManager {
    pub active_config: Arc<ArcSwap<ServerConfig>>,
}

// frontend https_sni_router
//     bind *:443
//     mode tcp
//     tcp-request inspect-delay 5s
//     tcp-request content accept if { req_ssl_hello_type 1 }
//
//     # Route internal gRPC nodes directly to port 8443 without terminating TLS
//     use_backend aura_mtls_grpc if { req_ssl_sni -i https://example.com }
//     default_backend aura_public_web
//
// backend aura_mtls_grpc
//     mode tcp
//     server aura_grpc 127.0.0.1:8443
//
// backend aura_public_web
//     mode tcp
//     server aura_web 127.0.0.1:8444
#[cfg(feature = "ssr")]
impl PublicWebTlsManager {
    pub fn init(mode: WebTlsMode) -> Result<Self> {
        let initial = match &mode {
            WebTlsMode::SelfSignedFallback => build_self_signed_web_config()?,
            WebTlsMode::CustomCerts {
                fullchain_path,
                privkey_path,
            } => load_pem_server_config(fullchain_path, privkey_path)?,
            WebTlsMode::AutoHttps { .. } => build_self_signed_web_config()?,
        };

        let active_config = Arc::new(ArcSwap::from_pointee(initial));

        match mode {
            WebTlsMode::CustomCerts {
                fullchain_path,
                privkey_path,
            } => {
                spawn_cert_file_watcher(active_config.clone(), fullchain_path, privkey_path)?;
            }
            WebTlsMode::AutoHttps {
                domain,
                contact_email,
                cache_dir,
            } => {
                spawn_acme_background_loop(domain, contact_email, cache_dir);
            }
            WebTlsMode::SelfSignedFallback => {}
        }

        Ok(Self { active_config })
    }
}

#[cfg(feature = "ssr")]
fn build_self_signed_web_config() -> Result<ServerConfig> {
    let cert = generate_simple_self_signed(vec![
        "localhost".to_string(),
        "127.0.0.1".to_string(),
    ])?;
    let cert_der = CertificateDer::from(cert.cert.der().to_vec());
    let key_der = PrivateKeyDer::try_from(cert.key_pair.serialize_der())
        .map_err(|e| anyhow::anyhow!(e))?;

    let mut cfg = ServerConfig::builder_with_provider(Arc::new(default_provider()))
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key_der)?;
    cfg.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(cfg)
}

#[cfg(feature = "ssr")]
fn load_pem_server_config(fullchain: &Path, privkey: &Path) -> Result<ServerConfig> {
    let mut cert_reader = BufReader::new(File::open(fullchain)?);
    let certs: Vec<CertificateDer<'static>> =
        rustls_pemfile::certs(&mut cert_reader).collect::<Result<_, _>>()?;

    let mut key_reader = BufReader::new(File::open(privkey)?);
    let key = rustls_pemfile::private_key(&mut key_reader)?
        .ok_or_else(|| anyhow::anyhow!("No private key found in privkey.pem"))?;

    let mut cfg = ServerConfig::builder_with_provider(Arc::new(default_provider()))
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(certs, key)?;
    cfg.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(cfg)
}

#[cfg(feature = "ssr")]
fn spawn_cert_file_watcher(
    swap: Arc<ArcSwap<ServerConfig>>,
    fullchain: PathBuf,
    privkey: PathBuf,
) -> Result<()> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<()>(8);
    let mut watcher: RecommendedWatcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        if res.is_ok() {
            let _ = tx.try_send(());
        }
    })?;

    if let Some(parent) = fullchain.parent() {
        watcher.watch(parent, RecursiveMode::NonRecursive)?;
    }
    if let Some(parent) = privkey.parent() {
        watcher.watch(parent, RecursiveMode::NonRecursive)?;
    }

    tokio::spawn(async move {
        let _keep_alive = watcher;
        while rx.recv().await.is_some() {
            // Debounce atomic Certbot symlink swaps
            tokio::time::sleep(Duration::from_millis(500)).await;
            while rx.try_recv().is_ok() {}
            if let Ok(new_cfg) = load_pem_server_config(&fullchain, &privkey) {
                swap.store(Arc::new(new_cfg));
            }
        }
    });

    Ok(())
}

#[cfg(feature = "ssr")]
fn spawn_acme_background_loop(domain: String, email: String, cache_dir: PathBuf) {
    tokio::spawn(async move {
        let mut state = AcmeConfig::new([domain])
            .contact([format!("mailto:{}", email)])
            .cache_option(Some(DirCache::new(cache_dir)))
            .directory_lets_encrypt(true)
            .state();

        while let Some(event) = state.next().await {
            if let Err(err) = event {
                tracing::error!("ACME renewal error: {:?}", err);
            }
        }
    });
}
