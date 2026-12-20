#[cfg(feature = "ssr")]
use crate::{
    anima_proto::{
        bootstrap_service_client::BootstrapServiceClient, EnrollNodeRequest,
        FinalizeEnrollmentRequest,
    },
    entities::node_certificate,
    security::ca::{CertMetadata, InternalCaService, SignedCertBundle},
};
#[cfg(feature = "ssr")]
use anyhow::{anyhow, bail, Context, Result};
#[cfg(feature = "ssr")]
use chrono::{DateTime, Utc};
#[cfg(feature = "ssr")]
use hyper_util::rt::TokioIo;
#[cfg(feature = "ssr")]
use rustls::{
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::ring::default_provider,
    pki_types::{CertificateDer, ServerName, UnixTime},
    ClientConfig, DigitallySignedStruct, Error as TlsError, SignatureScheme,
};
#[cfg(feature = "ssr")]
use sea_orm::{ActiveModelTrait, DatabaseConnection, Set};
#[cfg(feature = "ssr")]
use sha2::{Digest, Sha256};
#[cfg(feature = "ssr")]
use std::sync::Arc;
#[cfg(feature = "ssr")]
use tokio_rustls::TlsConnector;
#[cfg(feature = "ssr")]
use tonic::transport::{Endpoint, Uri};
#[cfg(feature = "ssr")]
use tower::service_fn;
#[cfg(feature = "ssr")]
use x509_parser::prelude::*;

/// Parses either:
/// 1. Raw node CLI format: `token:<secret>:sha256:<hex>`
/// 2. URI format: `aura://enroll?token=<secret>&sha256=<hex>`
#[cfg(feature = "ssr")]
pub fn parse_enrollment_token_uri(input: &str) -> Result<(String, String)> {
    let trimmed = input.trim();

    let (raw_token, raw_sha) = if let Some(rest) = trimmed.strip_prefix("token:") {
        rest.split_once(":sha256:")
            .ok_or_else(|| anyhow!("Expected format token:<secret>:sha256:<hex>"))?
    } else if let Some(without_scheme) = trimmed.strip_prefix("aura://enroll?") {
        let mut token: Option<&str> = None;
        let mut sha: Option<&str> = None;
        for pair in without_scheme.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                match k.trim() {
                    "token" => token = Some(v),
                    "sha256" => sha = Some(v),
                    _ => {}
                }
            }
        }
        (
            token.ok_or_else(|| anyhow!("Missing token parameter"))?,
            sha.ok_or_else(|| anyhow!("Missing sha256 parameter"))?,
        )
    } else {
        bail!("Token must start with 'token:' or 'aura://enroll?'");
    };

    let token = raw_token.trim().to_string();
    let sha256_hex: String = raw_sha
        .trim()
        .strip_prefix("sha256:")
        .unwrap_or(raw_sha.trim())
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ':')
        .collect::<String>()
        .to_lowercase();

    if token.is_empty() {
        bail!("Enrollment token cannot be empty");
    }
    if sha256_hex.len() != 64 || !sha256_hex.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!(
            "Invalid sha256 fingerprint (expected 64 hex chars, got {} chars)",
            sha256_hex.len()
        );
    }

    Ok((token, sha256_hex))
}

#[cfg(feature = "ssr")]
#[derive(Debug)]
struct FingerprintPinnedVerifier {
    expected_sha256_hex: String,
}

#[cfg(feature = "ssr")]
impl ServerCertVerifier for FingerprintPinnedVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, TlsError> {
        // 1. Check full DER leaf certificate SHA-256
        let full_der_hex = hex::encode(Sha256::digest(end_entity.as_ref()));
        if full_der_hex == self.expected_sha256_hex {
            return Ok(ServerCertVerified::assertion());
        }

        // 2. Check SubjectPublicKeyInfo (SPKI) SHA-256
        let mut spki_hex = String::new();
        if let Ok((_, cert)) = X509Certificate::from_der(end_entity.as_ref()) {
            spki_hex = hex::encode(Sha256::digest(cert.public_key().raw));
            if spki_hex == self.expected_sha256_hex {
                return Ok(ServerCertVerified::assertion());
            }
        }

        Err(TlsError::General(format!(
            "TOFU bootstrap certificate fingerprint mismatch: expected {}, got leaf_der={} (spki={})",
            self.expected_sha256_hex, full_der_hex, spki_hex
        )))
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &default_provider().signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &default_provider().signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[cfg(feature = "ssr")]
fn format_error_chain(err: &(dyn std::error::Error + 'static)) -> String {
    let mut parts = vec![err.to_string()];
    let mut current = err.source();
    while let Some(source) = current {
        parts.push(source.to_string());
        current = source.source();
    }
    parts.join(" -> ")
}

/// Connects to the un-enrolled Anima node's bootstrap TLS port, pins its SHA-256 fingerprint,
/// calls `anima.v1.BootstrapService/EnrollNode` to retrieve its CSR, signs it with the Internal Root CA,
/// calls `FinalizeEnrollment` to deliver `node.crt` + `ca.crt`, and records the lineage in SeaORM.
#[cfg(feature = "ssr")]
pub async fn enroll_remote_node(
    node_host_port: &str,
    token_uri: &str,
    meta: CertMetadata,
    ca: &InternalCaService,
    db: &DatabaseConnection,
) -> Result<SignedCertBundle> {
    let (setup_token, expected_sha256) = parse_enrollment_token_uri(token_uri)?;

    let mut tls_cfg = ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(FingerprintPinnedVerifier {
            expected_sha256_hex: expected_sha256,
        }))
        .with_no_client_auth();
    tls_cfg.alpn_protocols = vec![b"h2".to_vec()];

    let connector = TlsConnector::from(Arc::new(tls_cfg));
    let raw_addr = node_host_port
        .trim()
        .strip_prefix("https://")
        .or_else(|| node_host_port.trim().strip_prefix("http://"))
        .unwrap_or(node_host_port.trim());
    let target_addr = raw_addr.replacen("0.0.0.0:", "127.0.0.1:", 1);
    let connect_addr = target_addr.clone();

    let endpoint = Endpoint::try_from(format!("http://{}", target_addr))
        .context("Invalid node host:port endpoint")?;

    let channel = endpoint
        .connect_with_connector(service_fn(move |_: Uri| {
            let connector = connector.clone();
            let addr = connect_addr.clone();
            async move {
                let tcp = ::tokio::net::TcpStream::connect(&addr)
                    .await
                    .map_err(|e| {
                        std::io::Error::new(e.kind(), format!("TCP connect to {addr} failed: {e}"))
                    })?;
                let server_name = ServerName::try_from("localhost")
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
                let tls = connector.connect(server_name, tcp).await.map_err(|e| {
                    std::io::Error::new(
                        std::io::ErrorKind::ConnectionAborted,
                        format!("TLS handshake with {addr} failed: {e}"),
                    )
                })?;
                Ok::<_, std::io::Error>(TokioIo::new(tls))
            }
        }))
        .await
        .map_err(|e| {
            let chain = format_error_chain(&e);
            tracing::error!("Bootstrap TLS connection error to {target_addr}: {chain}");
            anyhow!("Failed to establish fingerprint-pinned TLS connection to {target_addr}: {chain}")
        })?;

    let mut client = BootstrapServiceClient::new(channel);

    // Step 1: Authenticate with setup_token and retrieve node's locally generated CSR
    let resp = client
        .enroll_node(EnrollNodeRequest {
            setup_token: setup_token.clone(),
            node_id: meta.node_id.clone(),
            scope: meta.scope.clone(),
        })
        .await
        .map_err(|s| anyhow!("Anima BootstrapService/EnrollNode failed: {s}"))?
        .into_inner();

    let csr_pem = String::from_utf8(resp.csr_pem)
        .context("Bootstrap node returned non-UTF8 CSR bytes")?;
    if csr_pem.trim().is_empty() {
        bail!("Bootstrap node returned an empty CSR");
    }

    // Step 2: Sign node CSR with Internal Root CA (24-hour TTL + custom OIDs)
    let bundle = ca.sign_node_csr(&csr_pem, meta.clone())?;

    // Step 3: Deliver signed node.crt + ca.crt via FinalizeEnrollment to trigger mTLS switchover
    let fin_resp = client
        .finalize_enrollment(FinalizeEnrollmentRequest {
            setup_token,
            node_cert_pem: bundle.node_crt_pem.as_bytes().to_vec(),
            ca_cert_pem: bundle.ca_crt_pem.as_bytes().to_vec(),
        })
        .await
        .map_err(|s| anyhow!("Anima BootstrapService/FinalizeEnrollment failed: {s}"))?
        .into_inner();

    if !fin_resp.accepted {
        bail!("Anima node rejected FinalizeEnrollment");
    }

    // Step 4: Record certificate lineage in SeaORM ledger
    let issued_at = DateTime::from_timestamp(
        bundle.issued_at.unix_timestamp(),
        bundle.issued_at.nanosecond(),
    )
        .unwrap_or_else(Utc::now);
    let expires_at = DateTime::from_timestamp(
        bundle.expires_at.unix_timestamp(),
        bundle.expires_at.nanosecond(),
    )
        .unwrap_or_else(Utc::now);

    let model = node_certificate::ActiveModel {
        cert_serial: Set(bundle.cert_serial_hex.clone()),
        node_id: Set(meta.node_id),
        node_hostname: Set(meta.node_hostname),
        issued_by: Set(meta.enrolled_by_user_id),
        parent_serial: Set(None),
        issued_at: Set(issued_at),
        expires_at: Set(expires_at),
        revoked_at: Set(None),
        revoked_reason: Set(None),
    };
    model
        .insert(db)
        .await
        .context("Failed to insert enrolled certificate into node_certificates ledger")?;

    Ok(bundle)
}
