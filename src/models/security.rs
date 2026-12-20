use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeCertificateRecord {
    pub id: i64,
    pub cert_serial: String,
    pub node_id: String,
    pub node_hostname: String,
    pub issued_by: String,
    pub parent_serial: Option<String>,
    pub issued_at: i64,
    pub expires_at: i64,
    pub revoked_at: Option<i64>,
    pub revoked_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardEnrollInput {
    pub host_port: String,
    pub setup_token_uri: String, // format: token:sha256:<hex_fingerprint>
    pub cluster_id: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualCsrInput {
    pub csr_pem: String,
    pub node_id: String,
    pub node_hostname: String,
    pub cluster_id: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedBundleOutput {
    pub node_cert_pem: String,
    pub ca_cert_pem: String,
    pub cert_serial: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PublicTlsMode {
    SelfSignedFallback,
    AutoHttps {
        domain: String,
        contact_email: String,
        production: bool,
    },
    CustomCerts {
        fullchain_path: String,
        privkey_path: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainTlsSettings {
    pub mode: PublicTlsMode,
}
