#[cfg(feature = "ssr")]
use crate::entities::node_certificate::{self, Entity as NodeCertEntity};
#[cfg(feature = "ssr")]
use crate::security::ca::OID_NODE_ID;
#[cfg(feature = "ssr")]
use rustls::{
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::ring::default_provider,
    pki_types::{CertificateDer, ServerName, UnixTime},
    server::danger::{ClientCertVerified, ClientCertVerifier},
    DigitallySignedStruct, DistinguishedName, Error as TlsError, RootCertStore, SignatureScheme,
};
#[cfg(feature = "ssr")]
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
#[cfg(feature = "ssr")]
use std::{
    collections::HashSet,
    sync::{Arc, RwLock},
};
#[cfg(feature = "ssr")]
use x509_parser::{
    der_parser::oid::Oid,
    prelude::*,
};

#[cfg(feature = "ssr")]
#[derive(Default, Debug)]
pub struct CrlState {
    pub revoked_serials: HashSet<String>,
    pub revoked_node_ids: HashSet<String>,
}

#[cfg(feature = "ssr")]
impl CrlState {
    pub async fn hydrate_from_db(db: &DatabaseConnection) -> anyhow::Result<Arc<RwLock<Self>>> {
        let revoked_rows = NodeCertEntity::find()
            .filter(node_certificate::Column::RevokedAt.is_not_null())
            .all(db)
            .await?;

        let mut state = Self::default();
        for row in revoked_rows {
            state.revoked_serials.insert(row.cert_serial.to_lowercase());
            state.revoked_node_ids.insert(row.node_id);
        }
        Ok(Arc::new(RwLock::new(state)))
    }

    pub fn revoke(&mut self, serial: &str, node_id: Option<&str>) {
        self.revoked_serials.insert(serial.to_lowercase());
        if let Some(id) = node_id {
            self.revoked_node_ids.insert(id.to_string());
        }
    }
}

#[cfg(feature = "ssr")]
#[derive(Debug)]
pub struct AuraMtlsVerifier {
    roots: Arc<RootCertStore>,
    crl: Arc<RwLock<CrlState>>,
}

#[cfg(feature = "ssr")]
impl AuraMtlsVerifier {
    pub fn new(ca_der: CertificateDer<'static>, crl: Arc<RwLock<CrlState>>) -> anyhow::Result<Self> {
        let mut roots = RootCertStore::empty();
        roots.add(ca_der)?;
        Ok(Self {
            roots: Arc::new(roots),
            crl,
        })
    }

    fn verify_chain_and_crl(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<(), TlsError> {
        // 1. Validate cryptographic chain against internal Root CA via rustls::webpki
        let verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(
            self.roots.clone(),
            Arc::new(default_provider()),
        )
            .build()
            .map_err(|e| TlsError::General(e.to_string()))?;

        verifier.verify_client_cert(end_entity, intermediates, now)?;

        // 2. Parse leaf certificate with x509-parser to inspect serial and OID node_id
        let (_, cert) = X509Certificate::from_der(end_entity.as_ref())
            .map_err(|_| TlsError::General("Invalid X.509 DER".into()))?;

        let serial_hex = hex::encode(cert.raw_serial());
        let target_oid = Oid::from(OID_NODE_ID)
            .map_err(|_| TlsError::General("Invalid OID".into()))?;

        let mut extracted_node_id: Option<String> = None;
        for ext in cert.extensions() {
            if ext.oid == target_oid {
                if let Some(val) = decode_der_utf8_string(ext.value) {
                    extracted_node_id = Some(val);
                }
            }
        }

        // 3. Reject immediately if serial or node_id exists in CrlState
        let crl = self.crl.read().map_err(|_| TlsError::General("CRL lock poisoned".into()))?;
        if crl.revoked_serials.contains(&serial_hex) {
            return Err(TlsError::General("Certificate revoked".into()));
        }
        if let Some(ref node_id) = extracted_node_id {
            if crl.revoked_node_ids.contains(node_id) {
                return Err(TlsError::General("Certificate revoked".into()));
            }
        }

        Ok(())
    }
}

/// Decodes a DER-encoded ASN.1 UTF8String (tag `0x0C`) without relying on `asn1-rs` re-exports.
#[cfg(feature = "ssr")]
pub fn decode_der_utf8_string(der: &[u8]) -> Option<String> {
    if der.first().copied()? != 0x0C || der.len() < 2 {
        return None;
    }
    let first_len = *der.get(1)?;
    let (len, offset) = if first_len & 0x80 == 0 {
        (first_len as usize, 2)
    } else {
        let num_octets = (first_len & 0x7F) as usize;
        if num_octets == 0 || num_octets > 4 || der.len() < 2 + num_octets {
            return None;
        }
        let mut len = 0usize;
        for &b in &der[2..2 + num_octets] {
            len = (len << 8) | (b as usize);
        }
        (len, 2 + num_octets)
    };
    let slice = der.get(offset..offset + len)?;
    std::str::from_utf8(slice).ok().map(str::to_owned)
}

#[cfg(feature = "ssr")]
impl ClientCertVerifier for AuraMtlsVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, TlsError> {
        self.verify_chain_and_crl(end_entity, intermediates, now)?;
        Ok(ClientCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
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
    ) -> Result<HandshakeSignatureValid, TlsError> {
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
impl ServerCertVerifier for AuraMtlsVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        self.verify_chain_and_crl(end_entity, intermediates, now)?;
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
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
    ) -> Result<HandshakeSignatureValid, TlsError> {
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
