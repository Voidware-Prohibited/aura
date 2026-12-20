#[cfg(feature = "ssr")]
use crate::{
    entities::node_certificate,
    proto::{control_frame, ControlFrame, RenewCertificateRequest, RenewCertificateResponse},
    security::{
        ca::{CertMetadata, InternalCaService},
        verifier::CrlState,
    },
};
#[cfg(feature = "ssr")]
use chrono::{DateTime, Utc};
#[cfg(feature = "ssr")]
use sea_orm::{ActiveModelTrait, DatabaseConnection, Set};
#[cfg(feature = "ssr")]
use std::sync::{Arc, RwLock};
#[cfg(feature = "ssr")]
use time::OffsetDateTime;
#[cfg(feature = "ssr")]
use tonic::Status;

#[derive(Clone, Debug)]
pub struct PeerCertIdentity {
    pub cert_serial: String,
    pub node_id: String,
    pub node_hostname: String,
    pub cluster_id: String,
    pub scope: String,
}

#[cfg(feature = "ssr")]
fn to_chrono_utc(dt: OffsetDateTime) -> DateTime<Utc> {
    DateTime::from_timestamp(dt.unix_timestamp(), dt.nanosecond()).unwrap_or_else(Utc::now)
}

/// Handles zero-downtime certificate renewal over an active mTLS ControlStream.
#[cfg(feature = "ssr")]
pub async fn handle_certificate_rotation(
    req: RenewCertificateRequest,
    peer: &PeerCertIdentity,
    crl: &Arc<RwLock<CrlState>>,
    ca: &InternalCaService,
    db: &DatabaseConnection,
) -> Result<ControlFrame, Status> {
    if req.csr_pem.trim().is_empty() {
        return Err(Status::invalid_argument("CSR PEM cannot be empty"));
    }

    // 1. Reject immediately if the calling certificate serial or node_id is revoked
    {
        let crl_guard = crl
            .read()
            .map_err(|_| Status::internal("CRL state lock poisoned"))?;
        if crl_guard
            .revoked_serials
            .contains(&peer.cert_serial.to_lowercase())
            || crl_guard.revoked_node_ids.contains(&peer.node_id)
        {
            return Err(Status::permission_denied(
                "Certificate or node is revoked; renewal denied",
            ));
        }
    }

    // 2. Sign the new CSR preserving the authenticated peer's identity metadata
    let meta = CertMetadata {
        node_id: peer.node_id.clone(),
        node_hostname: peer.node_hostname.clone(),
        cluster_id: peer.cluster_id.clone(),
        enrolled_by_user_id: format!("auto-rotation:{}", peer.cert_serial),
        scope: peer.scope.clone(),
    };

    let bundle = ca
        .sign_node_csr(&req.csr_pem, meta)
        .map_err(|e| Status::invalid_argument(format!("Failed to sign renewal CSR: {e}")))?;

    // 3. Record the lineage link (parent_serial = old cert_serial) in SeaORM
    let lineage_entry = node_certificate::ActiveModel {
        cert_serial: Set(bundle.cert_serial_hex.clone()),
        node_id: Set(peer.node_id.clone()),
        node_hostname: Set(peer.node_hostname.clone()),
        issued_by: Set("auto-rotation".to_string()),
        parent_serial: Set(Some(peer.cert_serial.clone())),
        issued_at: Set(to_chrono_utc(bundle.issued_at)),
        expires_at: Set(to_chrono_utc(bundle.expires_at)),
        revoked_at: Set(None),
        revoked_reason: Set(None),
    };

    lineage_entry
        .insert(db)
        .await
        .map_err(|e| Status::internal(format!("Failed to record certificate lineage: {e}")))?;

    // 4. Return the renewed certificate bundle on the active bidirectional stream
    Ok(ControlFrame {
        payload: Some(control_frame::Payload::RenewedCert(
            RenewCertificateResponse {
                node_crt_pem: bundle.node_crt_pem,
                ca_crt_pem: bundle.ca_crt_pem,
                cert_serial: bundle.cert_serial_hex,
            },
        )),
    })
}
