#[cfg(feature = "ssr")]
use anyhow::{Context, Result};
#[cfg(feature = "ssr")]
use rand::RngCore;
#[cfg(feature = "ssr")]
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, CertificateSigningRequestParams,
    CustomExtension, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose, SanType,
    SerialNumber, PKCS_ED25519,
};
#[cfg(feature = "ssr")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use std::{fs, path::Path};
#[cfg(feature = "ssr")]
use time::{Duration, OffsetDateTime};

/// Custom OIDs under Private Enterprise arc 1.3.6.1.4.1.99999.1.*
pub const OID_NODE_ID: &[u64] = &[1, 3, 6, 1, 4, 1, 99999, 1, 1];
pub const OID_CLUSTER_ID: &[u64] = &[1, 3, 6, 1, 4, 1, 99999, 1, 2];
pub const OID_ENROLLED_BY: &[u64] = &[1, 3, 6, 1, 4, 1, 99999, 1, 3];
pub const OID_SCOPE: &[u64] = &[1, 3, 6, 1, 4, 1, 99999, 1, 4];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CertMetadata {
    pub node_id: String,
    pub node_hostname: String,
    pub cluster_id: String,
    pub enrolled_by_user_id: String,
    pub scope: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SignedCertBundle {
    pub cert_serial_hex: String,
    pub node_crt_pem: String,
    pub ca_crt_pem: String,
    pub issued_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

#[cfg(feature = "ssr")]
pub struct InternalCaService {
    ca_cert: Certificate,
    ca_key: KeyPair,
    ca_crt_pem: String,
}

#[cfg(feature = "ssr")]
impl InternalCaService {
    /// Generates and stores ca.crt / ca.key on first boot, or loads existing ones.
    pub fn load_or_init(data_dir: &Path) -> Result<Self> {
        fs::create_dir_all(data_dir)?;
        let crt_path = data_dir.join("ca.crt");
        let key_path = data_dir.join("ca.key");

        if crt_path.exists() && key_path.exists() {
            let ca_crt_pem = fs::read_to_string(&crt_path)?;
            let ca_key_pem = fs::read_to_string(&key_path)?;
            let ca_key = KeyPair::from_pem(&ca_key_pem)?;
            let ca_params = CertificateParams::from_ca_cert_pem(&ca_crt_pem)?;
            let ca_cert = ca_params.self_signed(&ca_key)?;
            return Ok(Self {
                ca_cert,
                ca_key,
                ca_crt_pem,
            });
        }

        let ca_key = KeyPair::generate_for(&PKCS_ED25519)?;
        let mut params = CertificateParams::new(vec!["aura-internal-ca".into()])?;
        params
            .distinguished_name
            .push(DnType::CommonName, "Aura Internal Root CA");
        params
            .distinguished_name
            .push(DnType::OrganizationName, "Aura Control Plane");
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.key_usages = vec![
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::CrlSign,
            KeyUsagePurpose::DigitalSignature,
        ];
        let now = OffsetDateTime::now_utc();
        params.not_before = now - Duration::minutes(5);
        params.not_after = now + Duration::days(3650);

        let ca_cert = params.self_signed(&ca_key)?;
        let ca_crt_pem = ca_cert.pem();

        fs::write(&crt_path, &ca_crt_pem)?;
        fs::write(&key_path, ca_key.serialize_pem())?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
        }

        Ok(Self {
            ca_cert,
            ca_key,
            ca_crt_pem,
        })
    }

    pub fn ca_pem(&self) -> &str {
        &self.ca_crt_pem
    }

    pub fn ca_der(&self) -> Vec<u8> {
        self.ca_cert.der().to_vec()
    }

    /// Signs a node CSR with a strict 24-hour TTL and embeds metadata into SANs + custom OIDs.
    pub fn sign_node_csr(&self, csr_pem: &str, meta: CertMetadata) -> Result<SignedCertBundle> {
        let mut csr = CertificateSigningRequestParams::from_pem(csr_pem)
            .context("Failed to parse incoming PEM CSR")?;

        let mut serial_bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut serial_bytes);
        serial_bytes[0] &= 0x7F; // positive ASN.1 INTEGER
        let cert_serial_hex = hex::encode(serial_bytes);

        let issued_at = OffsetDateTime::now_utc();
        let expires_at = issued_at + Duration::hours(24);

        csr.params.serial_number = Some(SerialNumber::from_slice(&serial_bytes));
        csr.params.not_before = issued_at - Duration::minutes(2);
        csr.params.not_after = expires_at;
        csr.params.is_ca = IsCa::NoCa;
        csr.params.key_usages = vec![
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::KeyEncipherment,
        ];
        csr.params.extended_key_usages = vec![
            ExtendedKeyUsagePurpose::ClientAuth,
            ExtendedKeyUsagePurpose::ServerAuth,
        ];

        // Embed node_hostname and SPIFFE-style URI into X.509 SANs
        let spiffe_uri = format!("spiffe://aura/{}/{}", meta.cluster_id, meta.node_id)
            .try_into()
            .context("Invalid SPIFFE URI for SAN")?;
        let dns_name = meta
            .node_hostname
            .clone()
            .try_into()
            .context("Invalid DNS hostname for SAN")?;
        csr.params.subject_alt_names = vec![SanType::DnsName(dns_name), SanType::URI(spiffe_uri)];

        // Embed custom OIDs as DER UTF8String extensions
        csr.params.custom_extensions = vec![
            utf8_oid_ext(OID_NODE_ID, &meta.node_id),
            utf8_oid_ext(OID_CLUSTER_ID, &meta.cluster_id),
            utf8_oid_ext(OID_ENROLLED_BY, &meta.enrolled_by_user_id),
            utf8_oid_ext(OID_SCOPE, &meta.scope),
        ];

        let signed_cert = csr
            .signed_by(&self.ca_cert, &self.ca_key)
            .context("Failed to sign node CSR with Internal Root CA")?;

        Ok(SignedCertBundle {
            cert_serial_hex,
            node_crt_pem: signed_cert.pem(),
            ca_crt_pem: self.ca_crt_pem.clone(),
            issued_at,
            expires_at,
        })
    }
}

#[cfg(feature = "ssr")]
fn utf8_oid_ext(oid: &[u64], value: &str) -> CustomExtension {
    let mut der = vec![0x0C]; // ASN.1 UTF8String tag
    let bytes = value.as_bytes();
    if bytes.len() < 128 {
        der.push(bytes.len() as u8);
    } else {
        let len_bytes = (bytes.len() as u32).to_be_bytes();
        let start = len_bytes.iter().position(|&b| b != 0).unwrap_or(3);
        let octets = &len_bytes[start..];
        der.push(0x80 | (octets.len() as u8));
        der.extend_from_slice(octets);
    }
    der.extend_from_slice(bytes);
    CustomExtension::from_oid_content(oid, der)
}
