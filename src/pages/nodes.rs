use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};
use orbital::primitives::{
    CellAlign, ColumnType, ColumnWidth, DataRecord, DataTable, DataTableColumnDef,
    DataTableEvents, DataTableRowModel, DataTableSource, DataValue,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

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
pub struct UpdateNodePayload {
    pub node_id: String,
    pub display_name: String,
    pub short_code: String,
    pub cluster_id: String,
    pub node_hostname: String,
    pub grpc_endpoint: String,
    pub scope: String,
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

#[component]
pub fn NodesPage() -> impl IntoView {
    let nodes_resource = Resource::new(|| (), |_| async move { list_enrolled_nodes().await });
    let table_items: RwSignal<Vec<DataTableRowModel>> = RwSignal::new(Vec::new());

    // View node modal state
    let (viewing_node, set_viewing_node) = signal(Option::<EnrolledNodeDto>::None);

    // Delete confirmation modal state
    let (deleting_node, set_deleting_node) = signal(Option::<EnrolledNodeDto>::None);
    let (revoke_on_delete, set_revoke_on_delete) = signal(true);
    let (delete_error, set_delete_error) = signal(Option::<String>::None);

    let delete_action = Action::new(move |(node_id, revoke): &(String, bool)| {
        let node_id = node_id.clone();
        let revoke = *revoke;
        async move { delete_enrolled_node(node_id, revoke).await }
    });

    Effect::new(move |_| {
        if let Some(res) = delete_action.value().get() {
            match res {
                Ok(()) => {
                    set_deleting_node.set(None);
                    set_viewing_node.set(None);
                    set_delete_error.set(None);
                    nodes_resource.refetch();
                }
                Err(e) => set_delete_error.set(Some(e.to_string())),
            }
        }
    });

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
            set_viewing_node.set(Some(node));
        }
    };

    let open_delete_by_id = move |node_id: String| {
        if let Some(node) = all_nodes
            .get_untracked()
            .into_iter()
            .find(|n| n.node_id == node_id)
        {
            set_delete_error.set(None);
            set_revoke_on_delete.set(true);
            set_deleting_node.set(Some(node));
        }
    };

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
                    <button
                        type="button"
                        class="orb-badge orb-font-mono orb-cursor-pointer hover:orb-opacity-80"
                        title="View server details"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            open_view_by_id(id_for_view.clone());
                        }
                    >
                        {code}
                    </button>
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
                    <button
                        type="button"
                        class="orb-btn orb-btn-link orb-btn-xs orb-font-mono orb-p-0 orb-text-left"
                        title="View server details"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            open_view_by_id(id_for_view.clone());
                        }
                    >
                        {label}
                    </button>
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
                view! { <span class="orb-badge orb-badge-outline">{cluster}</span> }.into_any()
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
                view! { <span class="orb-badge orb-badge-success">{status}</span> }.into_any()
            })),
            ..Default::default()
        },
        DataTableColumnDef {
            field: "actions".into(),
            header_name: "Actions".into(),
            col_type: ColumnType::Actions,
            sortable: false,
            filterable: false,
            width: ColumnWidth::Fixed(165.0),
            align: CellAlign::Right,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let edit_href = format!("/config/nodes/{}/edit", record.id);
                let id_for_delete = record.id.clone();
                view! {
                    <div
                        class="orb-flex orb-items-center orb-justify-end orb-gap-2"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <a
                            href=edit_href
                            class="orb-btn orb-btn-sm orb-btn-secondary"
                        >
                            "Edit"
                        </a>
                        <button
                            type="button"
                            class="orb-btn orb-btn-sm orb-btn-danger"
                            on:click=move |_| open_delete_by_id(id_for_delete.clone())
                        >
                            "Delete"
                        </button>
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

    view! {
        <div class="orb-container orb-p-6 orb-space-y-6">
            <div class="orb-flex orb-items-center orb-justify-between orb-gap-4">
                <div>
                    <h1 class="orb-text-2xl orb-font-bold">"Enrolled Servers"</h1>
                    <p class="orb-text-sm orb-opacity-75">
                        "Manage cluster assignments, server display names, short codes, and mTLS enrollment lifecycle."
                    </p>
                </div>
                <div class="orb-flex orb-items-center orb-gap-3">
                    <a href="/config/servers/enroll" class="orb-btn orb-btn-primary">
                        "+ Enroll Server"
                    </a>
                </div>
            </div>

            <Suspense fallback=move || view! { <div class="orb-p-4">"Loading enrolled servers..."</div> }>
                {move || {
                    if let Some(Err(err)) = nodes_resource.get() {
                        return view! {
                            <div class="orb-alert orb-alert-error">
                                {format!("Failed to load enrolled servers: {err}")}
                            </div>
                        }.into_any();
                    }

                    view! {
                        <DataTable
                            columns=columns.clone()
                            data_source=data_source.clone()
                            items=table_items
                            data_table_events=data_table_events.clone()
                        />
                    }.into_any()
                }}
            </Suspense>

            // View Node Modal Dialog
            {move || viewing_node.get().map(|node| {
                let edit_href = format!("/nodes/{}/edit", node.node_id);
                let node_for_delete = node.clone();
                view! {
                    <div
                        class="orb-modal-backdrop"
                        on:click=move |_| set_viewing_node.set(None)
                    >
                        <div
                            class="orb-modal orb-max-w-lg orb-w-full orb-p-6 orb-space-y-4"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            <div class="orb-flex orb-items-center orb-justify-between">
                                <div class="orb-flex orb-items-center orb-gap-2">
                                    <span class="orb-badge orb-font-mono">{node.short_code.clone()}</span>
                                    <h2 class="orb-text-lg orb-font-bold">{node.display_name.clone()}</h2>
                                </div>
                                <button
                                    type="button"
                                    class="orb-btn orb-btn-ghost orb-btn-sm"
                                    on:click=move |_| set_viewing_node.set(None)
                                >
                                    "✕"
                                </button>
                            </div>

                            <div class="orb-grid orb-grid-cols-2 orb-gap-3 orb-text-sm">
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Node ID"</div>
                                    <div class="orb-font-mono">{node.node_id.clone()}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Cluster"</div>
                                    <div><span class="orb-badge orb-badge-outline">{node.cluster_id.clone()}</span></div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Hostname"</div>
                                    <div class="orb-font-mono">{node.node_hostname.clone()}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"gRPC Endpoint"</div>
                                    <div class="orb-font-mono">{node.grpc_endpoint.clone()}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Scope"</div>
                                    <div>{node.scope.clone()}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Status"</div>
                                    <div><span class="orb-badge orb-badge-success">{node.status.clone()}</span></div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Active Cert Serial"</div>
                                    <div class="orb-font-mono orb-text-xs">{node.active_cert_serial.clone()}</div>
                                </div>
                                <div>
                                    <div class="orb-text-xs orb-opacity-70">"Last Updated"</div>
                                    <div>{node.updated_at.clone()}</div>
                                </div>
                            </div>

                            <div class="orb-flex orb-justify-end orb-gap-2 orb-pt-2">
                                <button
                                    type="button"
                                    class="orb-btn orb-btn-secondary"
                                    on:click=move |_| set_viewing_node.set(None)
                                >
                                    "Close"
                                </button>
                                <a
                                    href=edit_href
                                    class="orb-btn orb-btn-primary"
                                    on:click=move |_| set_viewing_node.set(None)
                                >
                                    "Edit Server"
                                </a>
                                <button
                                    type="button"
                                    class="orb-btn orb-btn-danger"
                                    on:click=move |_| {
                                        set_delete_error.set(None);
                                        set_revoke_on_delete.set(true);
                                        set_deleting_node.set(Some(node_for_delete.clone()));
                                    }
                                >
                                    "Delete"
                                </button>
                            </div>
                        </div>
                    </div>
                }
            })}

            // Delete Confirmation Modal
            {move || deleting_node.get().map(|target| {
                let target_id = target.node_id.clone();
                let target_name = target.display_name.clone();
                let target_code = target.short_code.clone();
                view! {
                    <div
                        class="orb-modal-backdrop"
                        on:click=move |_| set_deleting_node.set(None)
                    >
                        <div
                            class="orb-modal orb-max-w-md orb-w-full orb-p-6 orb-space-y-4"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            <h2 class="orb-text-lg orb-font-bold">"Delete Enrolled Server"</h2>
                            <p class="orb-text-sm">
                                {format!(
                                    "Are you sure you want to remove {} [{}] ({}) from Aura?",
                                    target_name, target_code, target_id
                                )}
                            </p>

                            {move || delete_error.get().map(|err| view! {
                                <div class="orb-alert orb-alert-error">{err}</div>
                            })}

                            <label class="orb-flex orb-items-center orb-gap-2 orb-text-sm">
                                <input
                                    type="checkbox"
                                    prop:checked=revoke_on_delete
                                    on:change=move |ev| set_revoke_on_delete.set(event_target_checked(&ev))
                                />
                                <span>"Also revoke active mTLS certificates in CRL immediately"</span>
                            </label>

                            <div class="orb-flex orb-justify-end orb-gap-2 orb-pt-2">
                                <button
                                    type="button"
                                    class="orb-btn orb-btn-secondary"
                                    on:click=move |_| set_deleting_node.set(None)
                                >
                                    "Cancel"
                                </button>
                                <button
                                    type="button"
                                    class="orb-btn orb-btn-danger"
                                    disabled=move || delete_action.pending().get()
                                    on:click=move |_| {
                                        delete_action.dispatch((target_id.clone(), revoke_on_delete.get()));
                                    }
                                >
                                    {move || if delete_action.pending().get() { "Deleting..." } else { "Confirm Delete" }}
                                </button>
                            </div>
                        </div>
                    </div>
                }
            })}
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

    let (draft, set_draft) = signal(Option::<UpdateNodePayload>::None);
    let (save_error, set_save_error) = signal(Option::<String>::None);

    Effect::new(move |_| {
        if let Some(Ok(node)) = node_resource.get() {
            if draft.get_untracked().is_none() {
                set_draft.set(Some(UpdateNodePayload {
                    node_id: node.node_id,
                    display_name: node.display_name,
                    short_code: node.short_code,
                    cluster_id: node.cluster_id,
                    node_hostname: node.node_hostname,
                    grpc_endpoint: node.grpc_endpoint,
                    scope: node.scope,
                }));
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
                    nav_after_save("/nodes", Default::default());
                }
                Err(e) => set_save_error.set(Some(e.to_string())),
            }
        }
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
                <a href="/config/nodes" class="orb-btn orb-btn-secondary">
                    "← Back to Servers"
                </a>
            </div>

            {move || save_error.get().map(|err| view! {
                <div class="orb-alert orb-alert-error">{err}</div>
            })}

            <Suspense fallback=move || view! { <div class="orb-p-4">"Loading server configuration..."</div> }>
                {move || {
                    if let Some(Err(err)) = node_resource.get() {
                        return view! {
                            <div class="orb-alert orb-alert-error">
                                {format!("Failed to load server: {err}")}
                            </div>
                        }.into_any();
                    }

                    if draft.get().is_none() {
                        return view! { <div class="orb-p-4">"Loading server configuration..."</div> }.into_any();
                    }

                    view! {
                        <div class="orb-card orb-p-6 orb-space-y-4">
                            <div class="orb-grid orb-grid-cols-2 orb-gap-4">
                                <label class="orb-form-control">
                                    <span class="orb-label-text">"Server Name"</span>
                                    <input
                                        type="text"
                                        class="orb-input"
                                        prop:value=move || draft.get().map(|d| d.display_name).unwrap_or_default()
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            set_draft.update(|d| if let Some(d) = d { d.display_name = val; });
                                        }
                                    />
                                </label>

                                <label class="orb-form-control">
                                    <span class="orb-label-text">"Short Code Name"</span>
                                    <input
                                        type="text"
                                        class="orb-input orb-font-mono"
                                        maxlength="12"
                                        prop:value=move || draft.get().map(|d| d.short_code).unwrap_or_default()
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            set_draft.update(|d| if let Some(d) = d { d.short_code = val; });
                                        }
                                    />
                                </label>

                                <label class="orb-form-control">
                                    <span class="orb-label-text">"Cluster"</span>
                                    <input
                                        type="text"
                                        class="orb-input"
                                        prop:value=move || draft.get().map(|d| d.cluster_id).unwrap_or_default()
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            set_draft.update(|d| if let Some(d) = d { d.cluster_id = val; });
                                        }
                                    />
                                </label>

                                <label class="orb-form-control">
                                    <span class="orb-label-text">"Scope"</span>
                                    <input
                                        type="text"
                                        class="orb-input"
                                        prop:value=move || draft.get().map(|d| d.scope).unwrap_or_default()
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            set_draft.update(|d| if let Some(d) = d { d.scope = val; });
                                        }
                                    />
                                </label>

                                <label class="orb-form-control">
                                    <span class="orb-label-text">"Hostname"</span>
                                    <input
                                        type="text"
                                        class="orb-input"
                                        prop:value=move || draft.get().map(|d| d.node_hostname).unwrap_or_default()
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            set_draft.update(|d| if let Some(d) = d { d.node_hostname = val; });
                                        }
                                    />
                                </label>

                                <label class="orb-form-control">
                                    <span class="orb-label-text">"gRPC Endpoint"</span>
                                    <input
                                        type="text"
                                        class="orb-input orb-font-mono"
                                        prop:value=move || draft.get().map(|d| d.grpc_endpoint).unwrap_or_default()
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            set_draft.update(|d| if let Some(d) = d { d.grpc_endpoint = val; });
                                        }
                                    />
                                </label>
                            </div>

                            <div class="orb-flex orb-justify-end orb-gap-2 orb-pt-4">
                                <a href="/config/nodes" class="orb-btn orb-btn-secondary">
                                    "Cancel"
                                </a>
                                <button
                                    type="button"
                                    class="orb-btn orb-btn-primary"
                                    disabled=move || update_action.pending().get()
                                    on:click=move |_| {
                                        if let Some(current) = draft.get() {
                                            update_action.dispatch(current);
                                        }
                                    }
                                >
                                    {move || if update_action.pending().get() { "Saving..." } else { "Save Changes" }}
                                </button>
                            </div>
                        </div>
                    }.into_any()
                }}
            </Suspense>
        </div>
    }
}
