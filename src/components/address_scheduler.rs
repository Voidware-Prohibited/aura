use leptos::prelude::*;
use orbital::components::{Button, Card, CardContent, CardHeader, Input};
use orbital_base_components::ButtonAppearance;

#[server(QueueManualApiCall, "/api")]
pub async fn queue_manual_api_call(
    address: String,
    payload_json: String,
) -> Result<String, ServerFnError> {
    use crate::server::batcher::{AddressBatcher, ApiCallRequest, CallSource, QueuedItem};

    let batcher = use_context::<AddressBatcher>()
        .ok_or_else(|| ServerFnError::new("AddressBatcher missing from context"))?;

    let payload: serde_json::Value = serde_json::from_str(&payload_json)
        .map_err(|e| ServerFnError::new(format!("Invalid JSON payload: {e}")))?;

    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();

    batcher
        .enqueue(QueuedItem {
            req: ApiCallRequest {
                address,
                endpoint: "/manual".to_string(),
                payload,
                source: CallSource::UserManual,
            },
            reply: Some(reply_tx),
        })
        .await
        .map_err(ServerFnError::new)?;

    reply_rx
        .await
        .map_err(|_| ServerFnError::new("Batch worker dropped request"))?
        .map_err(ServerFnError::new)
}

#[server(UpsertHeartbeatSchedule, "/api")]
pub async fn upsert_heartbeat_schedule(
    address: String,
    interval_secs: i64,
    payload_json: String,
    enabled: bool,
) -> Result<(), ServerFnError> {
    use chrono::Utc;
    use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
    use crate::entities::heartbeat_schedule::{self, Entity as HeartbeatSchedule};

    let db = use_context::<DatabaseConnection>()
        .ok_or_else(|| ServerFnError::new("DatabaseConnection missing from context"))?;

    serde_json::from_str::<serde_json::Value>(&payload_json)
        .map_err(|e| ServerFnError::new(format!("Invalid JSON payload: {e}")))?;

    let existing = HeartbeatSchedule::find()
        .filter(heartbeat_schedule::Column::Address.eq(&address))
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let next_run = Utc::now().fixed_offset();

    if let Some(model) = existing {
        let mut active: heartbeat_schedule::ActiveModel = model.into();
        active.interval_secs = Set(interval_secs.max(1));
        active.payload_json = Set(payload_json);
        active.enabled = Set(enabled);
        active.next_run_at = Set(next_run);
        active.update(&db).await.map_err(|e| ServerFnError::new(e.to_string()))?;
    } else {
        let active = heartbeat_schedule::ActiveModel {
            address: Set(address),
            endpoint: Set("/heartbeat".to_string()),
            interval_secs: Set(interval_secs.max(1)),
            payload_json: Set(payload_json),
            enabled: Set(enabled),
            next_run_at: Set(next_run),
            ..Default::default()
        };
        active.insert(&db).await.map_err(|e| ServerFnError::new(e.to_string()))?;
    }

    Ok(())
}

#[component]
pub fn AddressSchedulerView() -> impl IntoView {
    let address = RwSignal::new(String::new());
    let interval_secs = RwSignal::new("60".to_string());
    let payload = RwSignal::new(r#"{"type": "heartbeat"}"#.to_string());
    let enabled = RwSignal::new(true);

    let save_schedule = ServerAction::<UpsertHeartbeatSchedule>::new();
    let trigger_now = ServerAction::<QueueManualApiCall>::new();

    view! {
        <Card>
            <CardHeader>
                <h2>"Address Heartbeat & Batch Configuration"</h2>
            </CardHeader>
            <CardContent>
                <div style="display: flex; flex-direction: column; gap: 1rem;">
                    <Input
                        // label="Target Address"
                        // placeholder="https://example.com"
                        bind=address
                    />
                    <Input
                        // label="Heartbeat Interval (Seconds)"
                        bind=interval_secs
                    />
                    <Input
                        // label="JSON Payload"
                        bind=payload
                    />

                    <div style="display: flex; gap: 0.75rem; align-items: center;">
                        <Button
                            appearance=ButtonAppearance::Primary
                            on:click=move |_| {
                                let secs = interval_secs.get().parse::<i64>().unwrap_or(60);
                                save_schedule.dispatch(UpsertHeartbeatSchedule {
                                    address: address.get(),
                                    interval_secs: secs,
                                    payload_json: payload.get(),
                                    enabled: enabled.get(),
                                });
                            }
                        >
                            "Save Heartbeat Schedule"
                        </Button>

                        <Button
                            appearance=ButtonAppearance::Secondary
                            on:click=move |_| {
                                trigger_now.dispatch(QueueManualApiCall {
                                    address: address.get(),
                                    payload_json: payload.get(),
                                });
                            }
                        >
                            "Trigger Manual Call (Batched)"
                        </Button>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}
