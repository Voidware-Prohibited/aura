use icondata as i;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};

use orbital::components::{Badge, Button, Caption2, Caption2Strong, Card, CardContent, CardHeader, Checkbox, Combobox, ComboboxBind, ComboboxOption, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface, DialogTitle, Divider, EmptyState, Field, Icon, Input, Material, Box, MessageBar, MessageBarIntent, Step, Stepper, Text, TextTag, Subtitle1, CardHeaderDescription, CardMedia, CardPreview, Skeleton, SkeletonItem};
use orbital::primitives::{
    CellAlign, ColumnType, ColumnWidth, DataRecord, DataTable, DataTableColumnDef,
    DataTableEvents, DataTableRowModel, DataTableSource, DataValue,
};
use orbital_base_components::{BadgeAppearance, BorderRadius, ButtonAppearance, ButtonSize, MaterialElevation, MaterialVariant, SkeletonItemSize, SpacingInset, StrokeWidth, ThemeColor};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use leptos_fluent::tr;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrolledNodeDto {
    pub node_id: String,
    pub display_name: String,
    pub short_code: String,
    pub cluster_id: String,
    pub node_hostname: String,
    pub grpc_endpoint: String,
    pub scope: String,
    pub active_cert_serial: String,
    pub status: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClusterOptionDto {
    pub id: i32,
    pub name: String,
    pub short_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateNodePayload {
    pub node_id: String,
    pub display_name: String,
    pub short_code: String,
    pub cluster_id: String,
    pub node_hostname: String,
    pub grpc_endpoint: String,
    pub scope: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrollmentWizardPayload {
    pub grpc_endpoint: String,
    pub enrollment_token: String,
    pub short_code: String,
    pub display_name: String,
    pub cluster_id: String,
    pub node_hostname: String,
    pub scope: String,
}

#[server(ListClusters, "/api")]
pub async fn list_clusters() -> Result<Vec<ClusterOptionDto>, ServerFnError> {
    use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement};

    let db = expect_context::<DatabaseConnection>();
    let rows = db
        .query_all(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT id, name, short_name FROM clusters ORDER BY name ASC".to_string(),
        ))
        .await
        .unwrap_or_default();

    let mut out: Vec<ClusterOptionDto> = rows
        .into_iter()
        .filter_map(|r| {
            let id: i32 = r.try_get("", "id").ok()?;
            let name: String = r.try_get("", "name").ok()?;
            let short_name: String = r.try_get("", "short_name").ok()?;
            Some(ClusterOptionDto {
                id,
                name,
                short_name,
            })
        })
        .collect();

    if out.is_empty() {
        out.push(ClusterOptionDto {
            id: 0,
            name: "Default Cluster".into(),
            short_name: "default".into(),
        });
    }

    Ok(out)
}

#[server(ListEnrolledNodes, "/api")]
pub async fn list_enrolled_nodes() -> Result<Vec<EnrolledNodeDto>, ServerFnError> {
    use crate::entities::{enrolled_node, node_certificate};
    use sea_orm::{
        ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
    };

    let db = expect_context::<DatabaseConnection>();

    let existing_nodes = enrolled_node::Entity::find()
        .order_by_asc(enrolled_node::Column::ClusterId)
        .order_by_asc(enrolled_node::Column::DisplayName)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let known_ids: HashSet<String> = existing_nodes.iter().map(|n| n.node_id.clone()).collect();

    let active_certs = node_certificate::Entity::find()
        .filter(node_certificate::Column::RevokedAt.is_null())
        .order_by_desc(node_certificate::Column::IssuedAt)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut backfilled = false;
    let mut seen_cert_nodes = HashSet::new();
    for cert in active_certs {
        if !known_ids.contains(&cert.node_id) && seen_cert_nodes.insert(cert.node_id.clone()) {
            let short_code = cert
                .node_id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .take(6)
                .collect::<String>()
                .to_uppercase();
            let now = chrono::Utc::now();
            let model = enrolled_node::ActiveModel {
                node_id: Set(cert.node_id.clone()),
                display_name: Set(cert.node_hostname.clone()),
                short_code: Set(if short_code.is_empty() {
                    "NODE".into()
                } else {
                    short_code
                }),
                cluster_id: Set("default".into()),
                node_hostname: Set(cert.node_hostname.clone()),
                grpc_endpoint: Set(format!("{}:8443", cert.node_hostname)),
                scope: Set("game-node".into()),
                active_cert_serial: Set(cert.cert_serial),
                status: Set("enrolled".into()),
                created_at: Set(now),
                updated_at: Set(now),
            };
            let _ = model.insert(&db).await;
            backfilled = true;
        }
    }

    let rows = if backfilled {
        enrolled_node::Entity::find()
            .order_by_asc(enrolled_node::Column::ClusterId)
            .order_by_asc(enrolled_node::Column::DisplayName)
            .all(&db)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
    } else {
        existing_nodes
    };

    Ok(rows
        .into_iter()
        .map(|r| EnrolledNodeDto {
            node_id: r.node_id,
            display_name: r.display_name,
            short_code: r.short_code,
            cluster_id: r.cluster_id,
            node_hostname: r.node_hostname,
            grpc_endpoint: r.grpc_endpoint,
            scope: r.scope,
            active_cert_serial: r.active_cert_serial,
            status: r.status,
            updated_at: r.updated_at.format("%Y-%m-%d %H:%M UTC").to_string(),
        })
        .collect())
}

#[server(GetEnrolledNode, "/api")]
pub async fn get_enrolled_node(node_id: String) -> Result<EnrolledNodeDto, ServerFnError> {
    use crate::entities::enrolled_node;
    use sea_orm::{DatabaseConnection, EntityTrait};

    let db = expect_context::<DatabaseConnection>();
    let r = enrolled_node::Entity::find_by_id(&node_id)
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Enrolled server not found"))?;

    Ok(EnrolledNodeDto {
        node_id: r.node_id,
        display_name: r.display_name,
        short_code: r.short_code,
        cluster_id: r.cluster_id,
        node_hostname: r.node_hostname,
        grpc_endpoint: r.grpc_endpoint,
        scope: r.scope,
        active_cert_serial: r.active_cert_serial,
        status: r.status,
        updated_at: r.updated_at.format("%Y-%m-%d %H:%M UTC").to_string(),
    })
}

#[server(CheckEnrollmentEndpoint, "/api")]
pub async fn check_enrollment_endpoint(endpoint: String) -> Result<String, ServerFnError> {
    use std::time::Duration;
    use tokio::net::TcpStream;
    use tokio::time::timeout;

    let raw = endpoint.trim();
    if raw.is_empty() {
        return Err(ServerFnError::new("Enrollment endpoint is required."));
    }

    let stripped = raw
        .strip_prefix("https://")
        .or_else(|| raw.strip_prefix("http://"))
        .unwrap_or(raw)
        .trim_end_matches('/');

    let (host, port) = stripped.rsplit_once(':').ok_or_else(|| {
        ServerFnError::new("Endpoint must include host and port (e.g. 127.0.0.1:8443).")
    })?;

    let port_num: u16 = port
        .parse()
        .map_err(|_| ServerFnError::new("Invalid port number in enrollment endpoint."))?;

    if host.trim().is_empty() || port_num == 0 {
        return Err(ServerFnError::new("Invalid host or port."));
    }

    let connect_host = if host == "0.0.0.0" { "127.0.0.1" } else { host };
    let addr = format!("{connect_host}:{port_num}");

    timeout(Duration::from_secs(4), TcpStream::connect(&addr))
        .await
        .map_err(|_| ServerFnError::new(format!("Connection timed out reaching {addr}")))?
        .map_err(|e| ServerFnError::new(format!("Unable to reach {addr}: {e}")))?;

    Ok(connect_host.to_string())
}

#[server(VerifyEnrollmentKey, "/api")]
pub async fn verify_enrollment_key(
    endpoint: String,
    enrollment_token: String,
) -> Result<String, ServerFnError> {
    let token = enrollment_token.trim();
    if token.is_empty() {
        return Err(ServerFnError::new("Enrollment key / token is required."));
    }

    let is_token_fmt = token.starts_with("token:") && token.contains(":sha256:");
    let is_uri_fmt = token.starts_with("aura://enroll?");

    if !is_token_fmt && !is_uri_fmt {
        return Err(ServerFnError::new(
            "Invalid key format. Expected token:<secret>:sha256:<fingerprint> or aura://enroll?...",
        ));
    }

    let fingerprint_part = if let Some((_, fp)) = token.rsplit_once(":sha256:") {
        fp.trim()
    } else if let Some(query) = token.strip_prefix("aura://enroll?") {
        query
            .split('&')
            .find_map(|kv| kv.strip_prefix("fp=").or_else(|| kv.strip_prefix("sha256=")))
            .unwrap_or("")
            .trim()
    } else {
        ""
    };

    let clean_fp = fingerprint_part.replace(':', "");
    if clean_fp.len() != 64 || !clean_fp.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ServerFnError::new(
            "SHA-256 certificate fingerprint in key must be 64 hex characters.",
        ));
    }

    let resolved_host = check_enrollment_endpoint(endpoint).await?;
    Ok(resolved_host)
}

#[server(CompleteWizardEnrollment, "/api")]
pub async fn complete_wizard_enrollment(
    payload: EnrollmentWizardPayload,
) -> Result<EnrolledNodeDto, ServerFnError> {
    use crate::{
        entities::{enrolled_node, node_certificate},
        grpc::enrollment::enroll_remote_node,
        security::ca::{CertMetadata, InternalCaService},
    };
    use sea_orm::{
        ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel,
        QueryFilter, QueryOrder, Set,
    };
    use std::sync::Arc;

    let db = expect_context::<DatabaseConnection>();
    let ca = expect_context::<Arc<InternalCaService>>();

    let cluster_id = if payload.cluster_id.trim().is_empty() {
        "default".to_string()
    } else {
        payload.cluster_id.trim().to_string()
    };

    let scope = if payload.scope.trim().is_empty() {
        "game-node".to_string()
    } else {
        payload.scope.trim().to_string()
    };

    let initial_hostname = if payload.node_hostname.trim().is_empty() {
        payload
            .grpc_endpoint
            .trim()
            .split(':')
            .next()
            .unwrap_or("node")
            .to_string()
    } else {
        payload.node_hostname.trim().to_string()
    };

    let metadata = CertMetadata {
        node_id: String::new(),
        node_hostname: initial_hostname.clone(),
        cluster_id: cluster_id.clone(),
        scope: scope.clone(),
        enrolled_by_user_id: String::new(),
    };

    let _bundle = enroll_remote_node(
        payload.grpc_endpoint.trim(),
        payload.enrollment_token.trim(),
        metadata,
        &ca,
        &db,
    )
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let issued_cert = node_certificate::Entity::find()
        .filter(node_certificate::Column::RevokedAt.is_null())
        .order_by_desc(node_certificate::Column::IssuedAt)
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let (resolved_node_id, resolved_hostname, resolved_serial) = if let Some(cert) = issued_cert {
        (cert.node_id, cert.node_hostname, cert.cert_serial)
    } else {
        (
            initial_hostname.clone(),
            initial_hostname,
            "unknown".to_string(),
        )
    };

    let short_code = if payload.short_code.trim().is_empty() {
        resolved_node_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(6)
            .collect::<String>()
            .to_uppercase()
    } else {
        payload.short_code.trim().to_uppercase()
    };

    let display_name = if payload.display_name.trim().is_empty() {
        resolved_hostname.clone()
    } else {
        payload.display_name.trim().to_string()
    };

    let hostname = if payload.node_hostname.trim().is_empty() {
        resolved_hostname
    } else {
        payload.node_hostname.trim().to_string()
    };

    let now = chrono::Utc::now();
    let dto = if let Some(existing) = enrolled_node::Entity::find_by_id(&resolved_node_id)
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
    {
        let mut active = existing.into_active_model();
        active.display_name = Set(display_name);
        active.short_code = Set(short_code);
        active.cluster_id = Set(cluster_id);
        active.node_hostname = Set(hostname);
        active.grpc_endpoint = Set(payload.grpc_endpoint.trim().to_string());
        active.scope = Set(scope);
        active.active_cert_serial = Set(resolved_serial);
        active.status = Set("enrolled".into());
        active.updated_at = Set(now);
        let saved = active
            .update(&db)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        EnrolledNodeDto {
            node_id: saved.node_id,
            display_name: saved.display_name,
            short_code: saved.short_code,
            cluster_id: saved.cluster_id,
            node_hostname: saved.node_hostname,
            grpc_endpoint: saved.grpc_endpoint,
            scope: saved.scope,
            active_cert_serial: saved.active_cert_serial,
            status: saved.status,
            updated_at: saved.updated_at.format("%Y-%m-%d %H:%M UTC").to_string(),
        }
    } else {
        let model = enrolled_node::ActiveModel {
            node_id: Set(resolved_node_id),
            display_name: Set(display_name),
            short_code: Set(short_code),
            cluster_id: Set(cluster_id),
            node_hostname: Set(hostname),
            grpc_endpoint: Set(payload.grpc_endpoint.trim().to_string()),
            scope: Set(scope),
            active_cert_serial: Set(resolved_serial),
            status: Set("enrolled".into()),
            created_at: Set(now),
            updated_at: Set(now),
        };
        let saved = model
            .insert(&db)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        EnrolledNodeDto {
            node_id: saved.node_id,
            display_name: saved.display_name,
            short_code: saved.short_code,
            cluster_id: saved.cluster_id,
            node_hostname: saved.node_hostname,
            grpc_endpoint: saved.grpc_endpoint,
            scope: saved.scope,
            active_cert_serial: saved.active_cert_serial,
            status: saved.status,
            updated_at: saved.updated_at.format("%Y-%m-%d %H:%M UTC").to_string(),
        }
    };

    Ok(dto)
}

#[server(UpdateEnrolledNode, "/api")]
pub async fn update_enrolled_node(payload: UpdateNodePayload) -> Result<(), ServerFnError> {
    use crate::entities::enrolled_node;
    use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, Set};

    let db = expect_context::<DatabaseConnection>();
    let record = enrolled_node::Entity::find_by_id(&payload.node_id)
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Enrolled node not found"))?;

    let mut active = record.into_active_model();
    active.display_name = Set(payload.display_name.trim().to_string());
    active.short_code = Set(payload.short_code.trim().to_uppercase());
    active.cluster_id = Set(payload.cluster_id.trim().to_string());
    active.node_hostname = Set(payload.node_hostname.trim().to_string());
    active.grpc_endpoint = Set(payload.grpc_endpoint.trim().to_string());
    active.scope = Set(payload.scope.trim().to_string());
    active.updated_at = Set(chrono::Utc::now());

    active
        .update(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

#[server(DeleteEnrolledNode, "/api")]
pub async fn delete_enrolled_node(
    node_id: String,
    revoke_certificates: bool,
) -> Result<(), ServerFnError> {
    use crate::{
        entities::{enrolled_node, node_certificate},
        security::verifier::CrlState,
    };
    use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
    use std::sync::{Arc, RwLock};

    let db = expect_context::<DatabaseConnection>();

    if revoke_certificates {
        let now = chrono::Utc::now();
        let active_certs = node_certificate::Entity::find()
            .filter(node_certificate::Column::NodeId.eq(&node_id))
            .filter(node_certificate::Column::RevokedAt.is_null())
            .all(&db)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        if let Some(crl) = use_context::<Arc<RwLock<CrlState>>>() {
            if let Ok(mut guard) = crl.write() {
                for cert in &active_certs {
                    guard.revoke(&cert.cert_serial, Some(&node_id));
                }
            }
        }

        node_certificate::Entity::update_many()
            .col_expr(
                node_certificate::Column::RevokedAt,
                sea_orm::sea_query::Expr::value(Some(now)),
            )
            .col_expr(
                node_certificate::Column::RevokedReason,
                sea_orm::sea_query::Expr::value(Some("Node deleted from control plane".to_string())),
            )
            .filter(node_certificate::Column::NodeId.eq(&node_id))
            .filter(node_certificate::Column::RevokedAt.is_null())
            .exec(&db)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
    }

    enrolled_node::Entity::delete_by_id(&node_id)
        .exec(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

fn node_to_row_model(node: &EnrolledNodeDto) -> DataTableRowModel {
    let mut values = HashMap::new();
    values.insert("short_code".into(), DataValue::Text(node.short_code.clone()));
    values.insert(
        "display_name".into(),
        DataValue::Text(node.display_name.clone()),
    );
    values.insert("node_id".into(), DataValue::Text(node.node_id.clone()));
    values.insert("cluster_id".into(), DataValue::Text(node.cluster_id.clone()));
    values.insert(
        "grpc_endpoint".into(),
        DataValue::Text(node.grpc_endpoint.clone()),
    );
    values.insert("scope".into(), DataValue::Text(node.scope.clone()));
    values.insert("status".into(), DataValue::Text(node.status.clone()));
    values.insert("actions".into(), DataValue::Text("Edit / Delete".into()));

    DataTableRowModel::new(DataRecord {
        id: node.node_id.clone(),
        values,
    })
}

/// Modal component for viewing a single node's full enrollment metadata.
#[component]
pub fn ViewNodeModal(
    open: RwSignal<bool>,
    node: RwSignal<Option<EnrolledNodeDto>>,
    on_edit: Callback<String>,
    on_request_delete: Callback<EnrolledNodeDto>,
) -> impl IntoView {
    Effect::new(move |_| {
        if !open.get() {
            node.set(None);
        }
    });

    view! {
        <Dialog open=open>
            <DialogSurface>
                <DialogBody>
                    <DialogTitle>
                        {move || node.get().map(|n| view! {
                            <div class="orb-flex orb-items-center orb-gap-2">
                                <Badge appearance=BadgeAppearance::Ghost>{n.short_code}</Badge>
                                <span>{n.display_name}</span>
                            </div>
                        })}
                    </DialogTitle>

                    <DialogContent>
                        {move || node.get().map(|n| view! {
                            <div class="orb-grid orb-grid-cols-2 orb-gap-4 orb-text-sm orb-py-2">
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Node ID"</div>
                                    <div class="orb-font-mono">{n.node_id}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Cluster"</div>
                                    <div><Badge appearance=BadgeAppearance::Outline>{n.cluster_id}</Badge></div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Hostname"</div>
                                    <div class="orb-font-mono">{n.node_hostname}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"gRPC Endpoint"</div>
                                    <div class="orb-font-mono">{n.grpc_endpoint}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Scope"</div>
                                    <div>{n.scope}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Status"</div>
                                    <div><Badge appearance=BadgeAppearance::Filled>{n.status}</Badge></div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Active Cert Serial"</div>
                                    <div class="orb-font-mono orb-text-xs">{n.active_cert_serial}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Last Updated"</div>
                                    <div>{n.updated_at}</div>
                                </div>
                            </div>
                        })}
                    </DialogContent>

                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            icon=i::LuX
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Close"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            icon=i::LuPencil
                            on_click=Callback::new(move |_| {
                                if let Some(n) = node.get_untracked() {
                                    open.set(false);
                                    on_edit.run(n.node_id);
                                }
                            })
                        >
                            "Edit Server"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Subtle
                            icon=i::LuTrash2
                            on_click=Callback::new(move |_| {
                                if let Some(n) = node.get_untracked() {
                                    open.set(false);
                                    on_request_delete.run(n);
                                }
                            })
                        >
                            "Delete"
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}

/// Modal component for confirming server deletion and optional CRL certificate revocation.
#[component]
pub fn DeleteNodeModal(
    open: RwSignal<bool>,
    node: RwSignal<Option<EnrolledNodeDto>>,
    on_deleted: Callback<()>,
) -> impl IntoView {
    let revoke_on_delete = RwSignal::new(true);
    let (delete_error, set_delete_error) = signal(Option::<String>::None);

    Effect::new(move |_| {
        if !open.get() {
            node.set(None);
            set_delete_error.set(None);
        }
    });

    let delete_action = Action::new(move |(node_id, revoke): &(String, bool)| {
        let node_id = node_id.clone();
        let revoke = *revoke;
        async move { delete_enrolled_node(node_id, revoke).await }
    });

    Effect::new(move |_| {
        if let Some(res) = delete_action.value().get() {
            match res {
                Ok(()) => {
                    set_delete_error.set(None);
                    open.set(false);
                    on_deleted.run(());
                }
                Err(e) => set_delete_error.set(Some(e.to_string())),
            }
        }
    });

    view! {
        <Dialog open=open>
            <DialogSurface>
                <DialogBody>
                    <DialogTitle>
                        "Delete Enrolled Server"
                    </DialogTitle>

                    <DialogContent>
                        <div class="orb-space-y-4 orb-py-2">
                            <p class="orb-text-sm">
                                {move || node.get().map(|target| {
                                    format!(
                                        "Are you sure you want to remove {} [{}] ({}) from Aura?",
                                        target.display_name, target.short_code, target.node_id
                                    )
                                }).unwrap_or_default()}
                            </p>

                            <Show when=move || delete_error.get().is_some()>
                                <MessageBar intent=MessageBarIntent::Error>
                                    {move || delete_error.get().unwrap_or_default()}
                                </MessageBar>
                            </Show>

                            <Checkbox
                                checked=revoke_on_delete
                                label="Also revoke active mTLS certificates in CRL immediately"
                            />
                        </div>
                    </DialogContent>

                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            icon=i::LuX
                            on_click=Callback::new(move |_| {
                                set_delete_error.set(None);
                                open.set(false);
                            })
                        >
                            "Cancel"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            icon=i::LuTrash2
                            disabled=Signal::derive(move || delete_action.pending().get())
                            on_click=Callback::new(move |_| {
                                if let Some(target) = node.get_untracked() {
                                    delete_action.dispatch((target.node_id, revoke_on_delete.get_untracked()));
                                }
                            })
                        >
                            {move || if delete_action.pending().get() { "Deleting..." } else { "Confirm Delete" }}
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}

#[component]
pub fn NodesPage() -> impl IntoView {
    let navigate = use_navigate();
    let nodes_resource = Resource::new(|| (), |_| async move { list_enrolled_nodes().await });
    let table_items: RwSignal<Vec<DataTableRowModel>> = RwSignal::new(Vec::new());

    let view_modal_open = RwSignal::new(false);
    let viewing_node = RwSignal::new(Option::<EnrolledNodeDto>::None);

    let delete_modal_open = RwSignal::new(false);
    let deleting_node = RwSignal::new(Option::<EnrolledNodeDto>::None);

    let all_nodes = Memo::new(move |_| {
        nodes_resource
            .get()
            .and_then(|res| res.ok())
            .unwrap_or_default()
    });

    Effect::new(move |_| {
        let rows: Vec<DataTableRowModel> = all_nodes
            .get()
            .iter()
            .map(node_to_row_model)
            .collect();
        table_items.set(rows);
    });

    let open_view_by_id = move |node_id: String| {
        if let Some(node) = all_nodes
            .get_untracked()
            .into_iter()
            .find(|n| n.node_id == node_id)
        {
            viewing_node.set(Some(node));
            view_modal_open.set(true);
        }
    };

    let open_delete_by_id = move |node_id: String| {
        if let Some(node) = all_nodes
            .get_untracked()
            .into_iter()
            .find(|n| n.node_id == node_id)
        {
            deleting_node.set(Some(node));
            delete_modal_open.set(true);
        }
    };

    let nav_edit = navigate.clone();
    let go_to_edit = Callback::new(move |node_id: String| {
        nav_edit(&format!("/config/servers/{node_id}/edit"), Default::default());
    });

    let columns = vec![
        DataTableColumnDef {
            field: "short_code".into(),
            header_name: "Code".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(0.6),
            align: CellAlign::Left,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let id_for_view = record.id.clone();
                let code = record
                    .get("short_code")
                    .map(|v| v.display_string())
                    .unwrap_or_default();
                view! {
                    <Button
                        appearance=ButtonAppearance::Subtle
                        size=ButtonSize::Small
                        on:click=move |ev| {
                            ev.stop_propagation();
                            open_view_by_id(id_for_view.clone());
                        }
                    >
                        <Badge appearance=BadgeAppearance::Ghost>{code}</Badge>
                    </Button>
                }
                    .into_any()
            })),
            ..Default::default()
        },
        DataTableColumnDef {
            field: "display_name".into(),
            header_name: "Server Name".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(1.3),
            align: CellAlign::Left,
            ..Default::default()
        },
        DataTableColumnDef {
            field: "node_id".into(),
            header_name: "Node ID".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(1.1),
            align: CellAlign::Left,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let id_for_view = record.id.clone();
                let label = record.id.clone();
                view! {
                    <Button
                        appearance=ButtonAppearance::Subtle
                        size=ButtonSize::Small
                        on:click=move |ev| {
                            ev.stop_propagation();
                            open_view_by_id(id_for_view.clone());
                        }
                    >
                        <span class="orb-font-mono">{label}</span>
                    </Button>
                }
                    .into_any()
            })),
            ..Default::default()
        },
        DataTableColumnDef {
            field: "cluster_id".into(),
            header_name: "Cluster".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(0.8),
            align: CellAlign::Left,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let cluster = record
                    .get("cluster_id")
                    .map(|v| v.display_string())
                    .unwrap_or_default();
                view! { <Badge appearance=BadgeAppearance::Outline>{cluster}</Badge> }.into_any()
            })),
            ..Default::default()
        },
        DataTableColumnDef {
            field: "grpc_endpoint".into(),
            header_name: "Endpoint".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(1.2),
            align: CellAlign::Left,
            ..Default::default()
        },
        DataTableColumnDef {
            field: "scope".into(),
            header_name: "Scope".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(0.8),
            align: CellAlign::Left,
            ..Default::default()
        },
        DataTableColumnDef {
            field: "status".into(),
            header_name: "Status".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(0.7),
            align: CellAlign::Left,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let status = record
                    .get("status")
                    .map(|v| v.display_string())
                    .unwrap_or_default();
                view! { <Badge appearance=BadgeAppearance::Filled>{status}</Badge> }.into_any()
            })),
            ..Default::default()
        },
        DataTableColumnDef {
            field: "actions".into(),
            header_name: "Actions".into(),
            col_type: ColumnType::Actions,
            sortable: false,
            filterable: false,
            width: ColumnWidth::Fixed(185.0),
            align: CellAlign::Right,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let id_for_edit = record.id.clone();
                let id_for_delete = record.id.clone();
                let edit_cb = go_to_edit;
                view! {
                    <div
                        class="inline-flex items-center justify-end gap-1"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <Button
                            appearance=ButtonAppearance::Subtle
                            size=ButtonSize::Small
                            attr:aria-label="Edit"
                            attr:title="Edit"
                            on:click=move |_| edit_cb.run(id_for_edit.clone())
                        >
                            <Icon icon=icondata::AiEditOutlined />
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Subtle
                            size=ButtonSize::Small
                            attr:aria-label="Delete"
                            attr:title="Delete"
                            on:click=move |_| open_delete_by_id(id_for_delete.clone())
                        >
                            <Icon icon=icondata::AiDeleteOutlined />
                        </Button>
                    </div>
                }
                    .into_any()
            })),
            ..Default::default()
        },
    ];

    let data_table_events = DataTableEvents {
        on_row_click: Some(Callback::new(move |(row_id,): (String,)| {
            open_view_by_id(row_id);
        })),
        ..Default::default()
    };

    let data_source = DataTableSource::client_signal(table_items);
    let nav_enroll = navigate.clone();

    view! {
        <div class="content-flex-container">
            <Material>
                <div style="padding: 16px">
                    <div class="orb-flex orb-items-center orb-justify-between orb-gap-4">
                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                            {move || tr!("nav-servers")}
                        </h3>
                        <Divider />

                        <Text tag=TextTag::P block=true>"Manage cluster assignments, server display names, short codes, and mTLS enrollment lifecycle."</Text>

                        <div style="display: flex; margin: 16px 0;">
                            <div style="display: inline-flex; flex-grow: 1; gap: 16px; justify-content: end;">
                                <a class="link-pseudobutton secondary" href="/config/nodes/enroll/fleet"><Icon class="link-pseudobutton-icon left" icon=icondata::BiImportRegular />{move || tr!("nav-site-configuration-enroll-fleet")}</a>
                                <a class="link-pseudobutton secondary" href="/config/nodes/enroll/"><Icon class="link-pseudobutton-icon left" icon=icondata::AiPlusOutlined />{move || tr!("nav-site-configuration-enroll-server")}</a>
                            </div>
                        </div>
                    </div>

                    <Suspense fallback=move || view! { <div class="orb-p-4">"Loading enrolled servers..."</div> }>
                        {move || {
                            if let Some(Err(err)) = nodes_resource.get() {
                                return view! {
                                    <MessageBar intent=MessageBarIntent::Error>
                                        {format!("Failed to load enrolled servers: {err}")}
                                    </MessageBar>
                                }.into_any();
                            }

                            view! {
                                <DataTable
                                    columns=columns.clone()
                                    data_source=data_source.clone()
                                    items=table_items
                                />
                            }.into_any()
                        }}
                    </Suspense>

                    <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                        {move || tr!("title-cluster")}
                    </h3>
                    <Divider />

                    <Text block=true>"Servers can be organized into Clusters"</Text>

                    <div style="display: inline-flex; gap: 16px; padding: 16px">
                        <a class="link-pseudobutton secondary" href="/config/servers/newcluster/">
                            <Icon icon=icondata::AiPlusOutlined class="link-pseudobutton-icon"/>
                            {move || tr!("title-add-cluster")}
                        </a>
                    </div>
                </div>
            </Material>
        </div>

        <ViewNodeModal
            open=view_modal_open
            node=viewing_node
            on_edit=go_to_edit
            on_request_delete=Callback::new(move |n: EnrolledNodeDto| {
                deleting_node.set(Some(n));
                delete_modal_open.set(true);
            })
        />

        <DeleteNodeModal
            open=delete_modal_open
            node=deleting_node
            on_deleted=Callback::new(move |_| {
                view_modal_open.set(false);
                nodes_resource.refetch();
            })
        />
    }
}

#[component]
pub fn EnrollConnectionInitialEmptyState() -> impl IntoView {
    view! {
        <Box
            padding=SpacingInset::all_m()
            foreground=ThemeColor::NeutralForeground1
            border_color=ThemeColor::NeutralStroke1
            radius=BorderRadius::Medium
            border_style="dashed"
            border_width=StrokeWidth::Thin
            class="box-server-preview"
        >
            <EmptyState
                message="No server connected"
                description="Enter a server address and port above to check its gRPC endpoint."
                icon=icondata::AiSearchOutlined
            />
        </Box>
    }
}

#[component]
pub fn EnrollConnectionValidationState() -> impl IntoView {
    view! {
        <Box
            padding=SpacingInset::all_m()
            foreground=ThemeColor::NeutralForeground1
            border_color=ThemeColor::NeutralStroke1
            radius=BorderRadius::Medium
            border_style="dashed"
            border_width=StrokeWidth::Thin
            class="box-server-preview"
        >
            <Skeleton>
                <SkeletonItem size=Signal::from(SkeletonItemSize::S120) />
                <div style="width: 70%; margin-top: 12px;">
                    <SkeletonItem size=Signal::from(SkeletonItemSize::S16) />
                </div>
            </Skeleton>
        </Box>
    }
}

/// Multi-step enrollment wizard reachable directly via `/config/nodes/enroll`.
/// Starts at step 0 ("Before You Start") and manages subsequent steps internally via state.
#[component]
pub fn EnrollNodeWizardPage() -> impl IntoView {
    let navigate = use_navigate();
    let step = RwSignal::new(0u32);

    let grpc_endpoint = RwSignal::new(String::new());
    let enrollment_token = RwSignal::new(String::new());
    let short_code = RwSignal::new(String::new());
    let display_name = RwSignal::new(String::new());
    let cluster_input_value = RwSignal::new("Default Cluster (default)".to_string());
    let selected_clusters = RwSignal::new(vec!["default".to_string()]);
    let location_input_value = RwSignal::new("Default Cluster (default)".to_string());
    let selected_location = RwSignal::new(vec!["default".to_string()]);
    let node_hostname = RwSignal::new(String::new());
    let scope = RwSignal::new("game-node".to_string());

    let (step_error, set_step_error) = signal(Option::<String>::None);

    let clusters_resource = Resource::new(|| (), |_| async move { list_clusters().await });

    let cluster_options = Memo::new(move |_| {
        clusters_resource
            .get()
            .and_then(|res| res.ok())
            .unwrap_or_else(|| {
                vec![ClusterOptionDto {
                    id: 0,
                    name: "Default Cluster".into(),
                    short_name: "default".into(),
                }]
            })
    });

    let locations_resource = Resource::new(|| (), |_| async move { list_clusters().await });

    let locations_options = Memo::new(move |_| {
        locations_resource
            .get()
            .and_then(|res| res.ok())
            .unwrap_or_else(|| {
                vec![ClusterOptionDto {
                    id: 0,
                    name: "Default Cluster".into(),
                    short_name: "default".into(),
                }]
            })
    });

    let check_endpoint_action = Action::new(move |ep: &String| {
        let ep = ep.clone();
        async move { check_enrollment_endpoint(ep).await }
    });

    Effect::new(move |_| {
        if let Some(res) = check_endpoint_action.value().get() {
            match res {
                Ok(resolved_host) => {
                    set_step_error.set(None);
                    if node_hostname.get_untracked().trim().is_empty() {
                        node_hostname.set(resolved_host);
                    }
                    step.set(2);
                }
                Err(e) => set_step_error.set(Some(e.to_string())),
            }
        }
    });

    let verify_key_action = Action::new(move |(ep, tok): &(String, String)| {
        let ep = ep.clone();
        let tok = tok.clone();
        async move { verify_enrollment_key(ep, tok).await }
    });

    Effect::new(move |_| {
        if let Some(res) = verify_key_action.value().get() {
            match res {
                Ok(resolved_host) => {
                    set_step_error.set(None);
                    if node_hostname.get_untracked().trim().is_empty() {
                        node_hostname.set(resolved_host);
                    }
                    step.set(3);
                }
                Err(e) => set_step_error.set(Some(e.to_string())),
            }
        }
    });

    let enroll_action = Action::new(move |payload: &EnrollmentWizardPayload| {
        let payload = payload.clone();
        async move { complete_wizard_enrollment(payload).await }
    });

    let nav_after_enroll = navigate.clone();
    Effect::new(move |_| {
        if let Some(res) = enroll_action.value().get() {
            match res {
                Ok(_) => {
                    set_step_error.set(None);
                    nav_after_enroll("/config/nodes", Default::default());
                }
                Err(e) => set_step_error.set(Some(e.to_string())),
            }
        }
    });

    let wizard_steps = vec![
        Step {
            label: "Before You Start".into(),
            status: Default::default(),
            message: Some("Prerequisites & network checklist".into()),
        },
        Step {
            label: "Connection".into(),
            status: Default::default(),
            message: Some("Validate enrollment endpoint".into()),
        },
        Step {
            label: "Authentication".into(),
            status: Default::default(),
            message: Some("Verify enrollment key & fingerprint".into()),
        },
        Step {
            label: "Topology".into(),
            status: Default::default(),
            message: Some("Assign code, display name & cluster".into()),
        },
    ];

    let nav_cancel = navigate.clone();
    let step_signal: Signal<u32> = step.into();

    view! {
        <div class="content-flex-container">
            <h1 class="orb-text-2xl orb-font-bold">"Enroll Game Server"</h1>

            <Stepper vertical=false steps=wizard_steps progress=step_signal />

            <Show when=move || step_error.get().is_some()>
                <MessageBar intent=MessageBarIntent::Error>
                    {move || step_error.get().unwrap_or_default()}
                </MessageBar>
            </Show>

            // Step 1: What you need before you start
            <Show when=move || step.get() == 0>
                <div class="orb-space-y-4">
                    <Material>
                        <div style="padding: 16px" class="orb-space-y-4">
                            <h2 class="orb-text-lg orb-font-bold">"Step 1: What You Need Before You Start"</h2>
                            <Text block=true>
                                "Before enrolling a new node into the Aura control plane, verify that you have the following ready:"
                            </Text>

                            <div style="display: flex; flex-direction: row; gap: 32px; justify-content: center; margin: 16px 0;">
                                <div data-testid="card-header-media" style="max-width: 360px;">
                                    <Card elevation=MaterialElevation::Raised variant=MaterialVariant::Outlined>
                                        <CardHeader>
                                            <Subtitle1>"Reachable Bootstrap Endpoint:"</Subtitle1>
                                            <CardHeaderDescription slot>
                                                <span>"Photo by Picsum"</span>
                                            </CardHeaderDescription>
                                        </CardHeader>
                                        <CardPreview>
                                            <div style="display: flex; justify-content: center; align-items: center;">
                                                <div style="margin: 0 32px;">
                                                    <Icon icon=icondata::AiApiOutlined width="196px" height="196px"/>
                                                </div>
                                            </div>

                                        </CardPreview>
                                        <CardContent>
                                            "The Anima node's bootstrap gRPC address and port (for example, "
                                            <code class="orb-font-mono">"10.0.1.42:8443"</code>
                                            ") reachable from the Aura server."
                                        </CardContent>
                                    </Card>
                                </div>
                                <div data-testid="card-header-media" style="max-width: 360px;">
                                    <Card elevation=MaterialElevation::Raised variant=MaterialVariant::Outlined>
                                        <CardHeader>
                                            <Subtitle1>"Bootstrap Enrollment Key:"</Subtitle1>
                                            <CardHeaderDescription slot>
                                                <span>"Photo by Picsum"</span>
                                            </CardHeaderDescription>
                                        </CardHeader>
                                        <CardPreview>
                                            <div style="display: flex; justify-content: center; align-items: center;">
                                                <div style="margin: 0 32px;">
                                                    <Icon icon=icondata::HiKeyOutlineLg width="196px" height="196px"/>
                                                </div>
                                            </div>

                                        </CardPreview>
                                        <CardContent>
                                            "The one-time setup token and SHA-256 certificate fingerprint printed by the Anima node on startup ("
                                            <code class="orb-font-mono">"token:<secret>:sha256:<hex>"</code>
                                            ")."
                                        </CardContent>
                                    </Card>
                                </div>
                                <div data-testid="card-header-media" style="max-width: 360px;">
                                    <Card elevation=MaterialElevation::Raised variant=MaterialVariant::Outlined>
                                        <CardHeader>
                                            <Subtitle1>"Cluster & Naming Plan:"</Subtitle1>
                                            <CardHeaderDescription slot>
                                                <span>"Photo by Picsum"</span>
                                            </CardHeaderDescription>
                                        </CardHeader>
                                        <CardPreview>
                                            <div style="display: flex; justify-content: center; align-items: center;">
                                                <div style="margin: 0 32px;">
                                                    <Icon icon=icondata::AiClusterOutlined width="196px" height="196px"/>
                                                </div>
                                            </div>

                                        </CardPreview>
                                        <CardContent>
                                            "A short server code (such as "
                                            <code class="orb-font-mono">"USE1-01"</code>
                                            "), human-readable display name, and target cluster assignment."
                                        </CardContent>
                                    </Card>
                                </div>
                            </div>
                            <Text block=true>
                                "Before enrolling a new node into the Aura control plane, verify that you have the following ready:"
                            </Text>
                        </div>
                    </Material>

                    <div style="display:flex; gap: 16px; margin-top: 32px;">
                        <div style="display: inline-flex; flex-grow: 1">
                            <a href="/config/servers/" class="link-pseudobutton secondary">
                                <Icon icon=icondata::LuArrowLeft class="link-pseudobutton-icon left"/>
                                "Cancel"
                            </a>
                        </div>
                        <div style="display: inline-flex;">
                            <Button
                                appearance=ButtonAppearance::Primary
                                on:click=move |_| {
                                    set_step_error.set(None);
                                    step.set(1);
                                }
                            >
                                "Start Enrollment"
                                <Icon icon=icondata::LuArrowRight class="link-pseudobutton-icon right"/>
                            </Button>
                        </div>
                    </div>
                </div>
            </Show>

            // Step 2: Connection
            <Show when=move || step.get() == 1>
                <div class="orb-space-y-4">
                    <Material>
                        <div style="padding: 16px" class="orb-space-y-4">
                            <h2 class="orb-text-lg orb-font-bold">"Step 2: Connection & Endpoint Verification"</h2>
                            <Text block=true>"Aura will test TCP reachability to the node's bootstrap listener before proceeding."</Text>
                            <Field label="Enrollment Endpoint (host:port)" required=true >
                                <div style="display:flex; flex-direction: row">
                                    <div style="display: flex; flex-grow: 1; flex-direction: column;">
                                        <Input
                                            bind=grpc_endpoint
                                            attr:placeholder="e.g. 127.0.0.1:8443 or node-01.internal:8443"
                                        />
                                        <Caption2 class="margin-top-8">"Aura will test TCP reachability to the node's bootstrap listener before proceeding."</Caption2>
                                    </div>
                                    <div style="display: flex">
                                        <div style="display: inline-flex; align-items: center; gap: 6px; height: 32px; flex-grow: 1; margin-left: 16px">
                                            <Icon icon=icondata::AiCheckCircleOutlined class="validation valid"/>
                                            <Caption2Strong class="validation valid">"Valid Address"</Caption2Strong>
                                        </div>
                                    </div>
                                </div>
                            </Field>
                            <div style="margin: 32px;">
                                <EnrollConnectionInitialEmptyState />
                            </div>
                        </div>
                    </Material>
                    <div style="display:flex; gap: 16px; margin-top: 32px;">
                        <div style="display: inline-flex; flex-grow: 1">
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on:click=move |_| {
                                    set_step_error.set(None);
                                    step.set(0);
                                }
                            >
                                <Icon icon=icondata::LuArrowLeft class="link-pseudobutton-icon left"/>
                                "Back"
                            </Button>
                        </div>
                        <div style="display: inline-flex;">
                            <Button
                                appearance=ButtonAppearance::Primary
                                disabled=Signal::derive(move || check_endpoint_action.pending().get())
                                on:click=move |_| {
                                    set_step_error.set(None);
                                    check_endpoint_action.dispatch(grpc_endpoint.get());
                                }
                            >
                                {move || if check_endpoint_action.pending().get() {
                                    "Checking Endpoint..."
                                } else {
                                    "Verify Endpoint & Continue"
                                }}
                                <Icon icon=icondata::LuWifi class="link-pseudobutton-icon right"/>
                            </Button>
                        </div>
                    </div>
                </div>
            </Show>

            // Step 3: Authentication
            <Show when=move || step.get() == 2>
                <Card>
                    <CardHeader>
                        <h2 class="orb-text-lg orb-font-bold">"Step 3: Authentication & Fingerprint Pinning"</h2>
                    </CardHeader>
                    <CardContent>
                        <div class="orb-space-y-4">
                            <Field
                                label="Bootstrap Enrollment Key"
                                required=true
                            >
                                <Input
                                    bind=enrollment_token
                                    attr:placeholder="token:...:sha256:..."
                                />
                                <Caption2>"Paste the token:<secret>:sha256:<hex> string or aura://enroll?... URI generated by the node."</Caption2>
                            </Field>

                            <div class="orb-flex orb-justify-between orb-pt-4">
                                <Button
                                    appearance=ButtonAppearance::Secondary
                                    icon=i::LuArrowLeft
                                    on:click=move |_| {
                                        set_step_error.set(None);
                                        step.set(1);
                                    }
                                >
                                    "Back"
                                </Button>
                                <Button
                                    appearance=ButtonAppearance::Primary
                                    icon=i::LuShieldCheck
                                    disabled=Signal::derive(move || verify_key_action.pending().get())
                                    on:click=move |_| {
                                        set_step_error.set(None);
                                        verify_key_action.dispatch((
                                            grpc_endpoint.get(),
                                            enrollment_token.get(),
                                        ));
                                    }
                                >
                                    {move || if verify_key_action.pending().get() {
                                        "Verifying Key..."
                                    } else {
                                        "Verify Key & Continue"
                                    }}
                                </Button>
                            </div>
                        </div>
                    </CardContent>
                </Card>
            </Show>

            // Step 4: Topology
            <Show when=move || step.get() == 3>
                <Card>
                    <CardHeader>
                        <h2 class="orb-text-lg orb-font-bold">"Step 4: Server Topology & Identity"</h2>
                    </CardHeader>
                    <CardContent>
                        <div class="orb-space-y-4">
                            <div class="orb-grid orb-grid-cols-2 orb-gap-4">
                                <Field
                                    label="Short Code"
                                    required=true
                                >
                                    <Input
                                        bind=short_code
                                        attr:placeholder="e.g. NA-E1"
                                    />
                                    <Caption2>"Compact identifier shown in badges and tables."</Caption2>
                                </Field>

                                <Field
                                    label="Display Name"
                                    required=true
                                >
                                    <Input
                                        bind=display_name
                                        attr:placeholder="e.g. US-East Survival #1"
                                    />
                                    <Caption2>"Friendly server name shown across Aura."</Caption2>
                                </Field>

                                <Field label="Cluster">
                                    <Combobox
                                        bind=ComboboxBind {
                                            value: cluster_input_value.into(),
                                            selected_options: selected_clusters.into(),
                                            id: MaybeProp::default(),
                                            name: MaybeProp::default(),
                                        }
                                        attr:placeholder="Select cluster..."
                                    >
                                        <For
                                            each=move || cluster_options.get()
                                            key=|c| c.short_name.clone()
                                            let:c
                                        >
                                            <ComboboxOption
                                                value=c.short_name.clone()
                                                text=format!("{} ({})", c.name, c.short_name)
                                            />
                                        </For>
                                    </Combobox>
                                    <Caption2>"Select the cluster this server belongs to."</Caption2>
                                </Field>

                                <Field label="Physical Location">
                                    <Combobox
                                        bind=ComboboxBind {
                                            value: location_input_value.into(),
                                            selected_options: selected_location.into(),
                                            id: MaybeProp::default(),
                                            name: MaybeProp::default(),
                                        }
                                        attr:placeholder="Select closest physical location..."
                                    >
                                        <For
                                            each=move || locations_options.get()
                                            key=|c| c.short_name.clone()
                                            let:c
                                        >
                                            <ComboboxOption
                                                value=c.short_name.clone()
                                                text=format!("{} ({})", c.name, c.short_name)
                                            />
                                        </For>
                                    </Combobox>
                                    <Caption2>"Select the city in the list closest to where the server is physically located."</Caption2>
                                </Field>

                                <Field label="Scope">
                                    <Input
                                        bind=scope
                                        attr:placeholder="game-node"
                                    />
                                    <Caption2>"X.509 certificate role embedded in custom OIDs."</Caption2>
                                </Field>

                                <Field label="Node Hostname">
                                    <Input
                                        bind=node_hostname
                                        attr:placeholder="node-01.internal"
                                    />
                                    <Caption2>"SAN hostname included in the signed certificate."</Caption2>
                                </Field>
                            </div>

                            <div class="orb-flex orb-justify-between orb-pt-4">
                                <Button
                                    appearance=ButtonAppearance::Secondary
                                    icon=i::LuArrowLeft
                                    on:click=move |_| {
                                        set_step_error.set(None);
                                        step.set(2);
                                    }
                                >
                                    "Back"
                                </Button>
                                <Button
                                    appearance=ButtonAppearance::Primary
                                    icon=i::LuCheck
                                    disabled=Signal::derive(move || enroll_action.pending().get())
                                    on:click=move |_| {
                                        set_step_error.set(None);
                                        let cluster_val = selected_clusters
                                            .get()
                                            .into_iter()
                                            .next()
                                            .unwrap_or_default();
                                        enroll_action.dispatch(EnrollmentWizardPayload {
                                            grpc_endpoint: grpc_endpoint.get(),
                                            enrollment_token: enrollment_token.get(),
                                            short_code: short_code.get(),
                                            display_name: display_name.get(),
                                            cluster_id: if cluster_val.trim().is_empty() {
                                                "default".into()
                                            } else {
                                                cluster_val
                                            },
                                            node_hostname: node_hostname.get(),
                                            scope: scope.get(),
                                        });
                                    }
                                >
                                    {move || if enroll_action.pending().get() {
                                        "Enrolling Server..."
                                    } else {
                                        "Complete Enrollment"
                                    }}
                                </Button>
                            </div>
                        </div>
                    </CardContent>
                </Card>
            </Show>
        </div>
    }
}

#[component]
pub fn EditNodePage() -> impl IntoView {
    let params = use_params_map();
    let navigate = use_navigate();

    let node_id = Memo::new(move |_| params.with(|p| p.get("id").unwrap_or_default()));

    let node_resource = Resource::new(
        move || node_id.get(),
        |id| async move {
            if id.is_empty() {
                Err(ServerFnError::new("Missing server ID"))
            } else {
                get_enrolled_node(id).await
            }
        },
    );

    let clusters_resource = Resource::new(|| (), |_| async move { list_clusters().await });

    let cluster_options = Memo::new(move |_| {
        clusters_resource
            .get()
            .and_then(|res| res.ok())
            .unwrap_or_else(|| {
                vec![ClusterOptionDto {
                    id: 0,
                    name: "Default Cluster".into(),
                    short_name: "default".into(),
                }]
            })
    });

    let loaded = RwSignal::new(false);
    let display_name = RwSignal::new(String::new());
    let short_code = RwSignal::new(String::new());
    let cluster_input_value = RwSignal::new("default".to_string());
    let selected_clusters = RwSignal::new(vec!["default".to_string()]);
    let node_hostname = RwSignal::new(String::new());
    let grpc_endpoint = RwSignal::new(String::new());
    let scope = RwSignal::new(String::new());
    let (save_error, set_save_error) = signal(Option::<String>::None);

    Effect::new(move |_| {
        if let Some(Ok(node)) = node_resource.get() {
            if !loaded.get_untracked() {
                display_name.set(node.display_name);
                short_code.set(node.short_code);
                cluster_input_value.set(node.cluster_id.clone());
                selected_clusters.set(vec![node.cluster_id]);
                node_hostname.set(node.node_hostname);
                grpc_endpoint.set(node.grpc_endpoint);
                scope.set(node.scope);
                loaded.set(true);
            }
        }
    });

    let update_action = Action::new(move |payload: &UpdateNodePayload| {
        let payload = payload.clone();
        async move { update_enrolled_node(payload).await }
    });

    let nav_after_save = navigate.clone();
    Effect::new(move |_| {
        if let Some(res) = update_action.value().get() {
            match res {
                Ok(()) => {
                    nav_after_save("/config/nodes", Default::default());
                }
                Err(e) => set_save_error.set(Some(e.to_string())),
            }
        }
    });

    let nav_back = navigate.clone();
    let on_cancel_click = Callback::new(move |_: leptos::ev::MouseEvent| {
        navigate("/config/nodes", Default::default());
    });

    view! {
        <div class="orb-container orb-max-w-2xl orb-p-6 orb-space-y-6">
            <div class="orb-flex orb-items-center orb-justify-between">
                <div>
                    <h1 class="orb-text-2xl orb-font-bold">"Edit Enrolled Server"</h1>
                    <p class="orb-text-sm orb-opacity-75">
                        {move || format!("Node ID: {}", node_id.get())}
                    </p>
                </div>
                <Button
                    appearance=ButtonAppearance::Secondary
                    icon=i::LuArrowLeft
                    on:click=move |_| nav_back("/config/nodes", Default::default())
                >
                    "Back to Servers"
                </Button>
            </div>

            <Show when=move || save_error.get().is_some()>
                <MessageBar intent=MessageBarIntent::Error>
                    {move || save_error.get().unwrap_or_default()}
                </MessageBar>
            </Show>

            <Suspense fallback=move || view! { <div class="orb-p-4">"Loading server configuration..."</div> }>
                {move || {
                    if let Some(Err(err)) = node_resource.get() {
                        return view! {
                            <MessageBar intent=MessageBarIntent::Error>
                                {format!("Failed to load server: {err}")}
                            </MessageBar>
                        }.into_any();
                    }

                    view! {
                        <Show when=move || loaded.get()>
                            <Card>
                                <CardContent>
                                    <div class="orb-space-y-4">
                                        <div class="orb-grid orb-grid-cols-2 orb-gap-4">
                                            <Field label="Server Name" required=true>
                                                <Input bind=display_name />
                                            </Field>

                                            <Field label="Short Code Name" required=true>
                                                <Input bind=short_code />
                                            </Field>

                                            <Field label="Cluster">
                                                <Combobox
                                                    bind=ComboboxBind {
                                                        value: cluster_input_value.into(),
                                                        selected_options: selected_clusters.into(),
                                                        id: MaybeProp::default(),
                                                        name: MaybeProp::default(),
                                                    }
                                                    attr:placeholder="Select cluster..."
                                                >
                                                    <For
                                                        each=move || cluster_options.get()
                                                        key=|c| c.short_name.clone()
                                                        let:c
                                                    >
                                                        <ComboboxOption
                                                            value=c.short_name.clone()
                                                            text=format!("{} ({})", c.name, c.short_name)
                                                        />
                                                    </For>
                                                </Combobox>
                                            </Field>

                                            <Field label="Scope">
                                                <Input bind=scope />
                                            </Field>

                                            <Field label="Hostname">
                                                <Input bind=node_hostname />
                                            </Field>

                                            <Field label="gRPC Endpoint">
                                                <Input bind=grpc_endpoint />
                                            </Field>
                                        </div>

                                        <div class="orb-flex orb-justify-end orb-gap-2 orb-pt-4">
                                            <Button
                                                appearance=ButtonAppearance::Secondary
                                                icon=i::LuX
                                                on:click=move |ev| on_cancel_click.run(ev)
                                            >
                                                "Cancel"
                                            </Button>
                                            <Button
                                                appearance=ButtonAppearance::Primary
                                                icon=i::LuSave
                                                disabled=Signal::derive(move || update_action.pending().get())
                                                on:click=move |_| {
                                                    let cluster_val = selected_clusters
                                                        .get()
                                                        .into_iter()
                                                        .next()
                                                        .unwrap_or_default();
                                                    update_action.dispatch(UpdateNodePayload {
                                                        node_id: node_id.get(),
                                                        display_name: display_name.get(),
                                                        short_code: short_code.get(),
                                                        cluster_id: if cluster_val.trim().is_empty() {
                                                            "default".into()
                                                        } else {
                                                            cluster_val
                                                        },
                                                        node_hostname: node_hostname.get(),
                                                        grpc_endpoint: grpc_endpoint.get(),
                                                        scope: scope.get(),
                                                    });
                                                }
                                            >
                                                {move || if update_action.pending().get() { "Saving..." } else { "Save Changes" }}
                                            </Button>
                                        </div>
                                    </div>
                                </CardContent>
                            </Card>
                        </Show>
                    }.into_any()
                }}
            </Suspense>
        </div>
    }
}
