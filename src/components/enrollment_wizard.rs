use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ManualSignResult {
    pub cert_serial: String,
    pub node_crt_pem: String,
    pub ca_crt_pem: String,
}

#[server(EnrollRemoteNode, "/api")]
pub async fn enroll_remote_node_action(
    host_port: String,
    token_uri: String,
    node_id: String,
    node_hostname: String,
    cluster_id: String,
    scope: String,
) -> Result<String, ServerFnError> {
    use crate::{
        grpc::enrollment::enroll_remote_node,
        security::ca::{CertMetadata, InternalCaService},
    };
    use sea_orm::DatabaseConnection;
    use std::sync::Arc;

    let ca = expect_context::<Arc<InternalCaService>>();
    let db = expect_context::<DatabaseConnection>();

    let meta = CertMetadata {
        node_id,
        node_hostname,
        cluster_id,
        enrolled_by_user_id: "admin-wizard".into(),
        scope,
    };

    let bundle = enroll_remote_node(&host_port, &token_uri, meta, &ca, &db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(bundle.cert_serial_hex)
}

#[server(SignManualCsr, "/api")]
pub async fn sign_manual_csr(
    csr_pem: String,
    node_id: String,
    node_hostname: String,
    cluster_id: String,
    scope: String,
) -> Result<ManualSignResult, ServerFnError> {
    use crate::{
        entities::node_certificate,
        security::ca::{CertMetadata, InternalCaService},
    };
    use chrono::{DateTime, Utc};
    use sea_orm::{ActiveModelTrait, DatabaseConnection, Set};
    use std::sync::Arc;

    let ca = expect_context::<Arc<InternalCaService>>();
    let db = expect_context::<DatabaseConnection>();

    let meta = CertMetadata {
        node_id: node_id.clone(),
        node_hostname: node_hostname.clone(),
        cluster_id,
        enrolled_by_user_id: "manual-csr-wizard".into(),
        scope,
    };

    let bundle = ca
        .sign_node_csr(&csr_pem, meta)
        .map_err(|e| ServerFnError::new(e.to_string()))?;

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

    let active_model = node_certificate::ActiveModel {
        cert_serial: Set(bundle.cert_serial_hex.clone()),
        node_id: Set(node_id),
        node_hostname: Set(node_hostname),
        issued_by: Set("manual-csr-wizard".to_string()),
        parent_serial: Set(None),
        issued_at: Set(issued_at),
        expires_at: Set(expires_at),
        revoked_at: Set(None),
        revoked_reason: Set(None),
    };

    active_model
        .insert(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(ManualSignResult {
        cert_serial: bundle.cert_serial_hex,
        node_crt_pem: bundle.node_crt_pem,
        ca_crt_pem: bundle.ca_crt_pem,
    })
}

#[component]
pub fn EnrollmentWizard() -> impl IntoView {
    let (active_tab, set_active_tab) = signal("auto");

    // Shared identity fields
    let (node_id, set_node_id) = signal(String::new());
    let (node_hostname, set_node_hostname) = signal(String::new());
    let (cluster_id, set_cluster_id) = signal("default".to_string());
    let (scope, set_scope) = signal("game-node".to_string());

    // Automated enrollment fields
    let (host_port, set_host_port) = signal(String::new());
    let (token_uri, set_token_uri) = signal(String::new());

    // Manual CSR fields
    let (csr_pem, set_csr_pem) = signal(String::new());

    let auto_action = ServerAction::<EnrollRemoteNode>::new();
    let manual_action = ServerAction::<SignManualCsr>::new();

    view! {
        <div class="aura-enrollment-wizard">
            <h2>"Enroll Game Server Node"</h2>
            <p>"Provision a 24-hour mutual-TLS certificate signed by the Aura Internal Root CA."</p>

            <div class="tab-bar">
                <button
                    type="button"
                    on:click=move |_| set_active_tab.set("auto")
                >
                    "Automated Enrollment (TOFU Pinning)"
                </button>
                <button
                    type="button"
                    on:click=move |_| set_active_tab.set("manual")
                >
                    "Advanced / Manual CSR"
                </button>
            </div>

            <div class="shared-metadata">
                <label>
                    "Node ID"
                    <input
                        type="text"
                        placeholder="node-us-west-01"
                        prop:value=node_id
                        on:input=move |ev| set_node_id.set(event_target_value(&ev))
                    />
                </label>
                <label>
                    "Node Hostname (DNS SAN)"
                    <input
                        type="text"
                        placeholder="node01.internal.aura"
                        prop:value=node_hostname
                        on:input=move |ev| set_node_hostname.set(event_target_value(&ev))
                    />
                </label>
                <label>
                    "Cluster ID"
                    <input
                        type="text"
                        prop:value=cluster_id
                        on:input=move |ev| set_cluster_id.set(event_target_value(&ev))
                    />
                </label>
                <label>
                    "Scope"
                    <input
                        type="text"
                        prop:value=scope
                        on:input=move |ev| set_scope.set(event_target_value(&ev))
                    />
                </label>
            </div>

            {move || if active_tab.get() == "auto" {
                view! {
                    <div class="tab-panel">
                        <label>
                            "Bootstrap Host:Port"
                            <input
                                type="text"
                                placeholder="10.0.1.42:8445"
                                prop:value=host_port
                                on:input=move |ev| set_host_port.set(event_target_value(&ev))
                            />
                        </label>
                        <label>
                            "Bootstrap Token URI (aura://enroll?token=...&sha256=...)"
                            <input
                                type="text"
                                placeholder="aura://enroll?token=...&sha256=..."
                                prop:value=token_uri
                                on:input=move |ev| set_token_uri.set(event_target_value(&ev))
                            />
                        </label>
                        <button
                            type="button"
                            on:click=move |_| {
                                auto_action.dispatch(EnrollRemoteNode {
                                    host_port: host_port.get(),
                                    token_uri: token_uri.get(),
                                    node_id: node_id.get(),
                                    node_hostname: node_hostname.get(),
                                    cluster_id: cluster_id.get(),
                                    scope: scope.get(),
                                });
                            }
                        >
                            "Verify Fingerprint & Enroll Node"
                        </button>
                        {move || auto_action.value().get().map(|res| match res {
                            Ok(serial) => view! {
                                <p class="success">"Enrolled successfully. Certificate Serial: " <code>{serial}</code></p>
                            }.into_any(),
                            Err(err) => view! {
                                <p class="error">"Enrollment failed: " {err.to_string()}</p>
                            }.into_any(),
                        })}
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="tab-panel">
                        <p>"Run " <code>"aura-node --gen-csr"</code> " on the target server and paste the PEM CSR below."</p>
                        <textarea
                            rows="8"
                            placeholder="-----BEGIN CERTIFICATE REQUEST-----"
                            prop:value=csr_pem
                            on:input=move |ev| set_csr_pem.set(event_target_value(&ev))
                        />
                        <button
                            type="button"
                            on:click=move |_| {
                                manual_action.dispatch(SignManualCsr {
                                    csr_pem: csr_pem.get(),
                                    node_id: node_id.get(),
                                    node_hostname: node_hostname.get(),
                                    cluster_id: cluster_id.get(),
                                    scope: scope.get(),
                                });
                            }
                        >
                            "Sign CSR & Issue 24h Certificate"
                        </button>
                        {move || manual_action.value().get().map(|res| match res {
                            Ok(signed) => view! {
                                <div class="signed-bundle">
                                    <p>"Issued Serial: " <code>{signed.cert_serial}</code></p>
                                    <label>"node.crt"</label>
                                    <textarea readonly rows="6" prop:value=signed.node_crt_pem />
                                    <label>"ca.crt"</label>
                                    <textarea readonly rows="6" prop:value=signed.ca_crt_pem />
                                </div>
                            }.into_any(),
                            Err(err) => view! {
                                <p class="error">"Signing failed: " {err.to_string()}</p>
                            }.into_any(),
                        })}
                    </div>
                }.into_any()
            }}
        </div>
    }
}
