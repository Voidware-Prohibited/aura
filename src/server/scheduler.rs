use std::time::Duration;
use chrono::{Duration as ChronoDuration, Utc};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use crate::entities::heartbeat_schedule::{self, Entity as HeartbeatSchedule};
use crate::server::batcher::{AddressBatcher, ApiCallRequest, CallSource, QueuedItem};

pub async fn start_heartbeat_loop(batcher: AddressBatcher, db: DatabaseConnection) {
    let mut ticker = tokio::time::interval(Duration::from_secs(5));

    loop {
        ticker.tick().await;
        let now = Utc::now().fixed_offset();

        let Ok(due_jobs) = HeartbeatSchedule::find()
            .filter(heartbeat_schedule::Column::Enabled.eq(true))
            .filter(heartbeat_schedule::Column::NextRunAt.lte(now))
            .all(&db)
            .await
        else {
            continue;
        };

        for job in due_jobs {
            let next_run = now + ChronoDuration::seconds(job.interval_secs.max(1));
            let mut active: heartbeat_schedule::ActiveModel = job.clone().into();
            active.next_run_at = Set(next_run);
            let _ = active.update(&db).await;

            let payload: serde_json::Value = serde_json::from_str(&job.payload_json)
                .unwrap_or_else(|_| serde_json::json!({ "type": "heartbeat" }));

            let _ = batcher
                .enqueue(QueuedItem {
                    req: ApiCallRequest {
                        address: job.address,
                        endpoint: job.endpoint,
                        payload,
                        source: CallSource::Heartbeat { schedule_id: job.id },
                    },
                    reply: None,
                })
                .await;
        }
    }
}
