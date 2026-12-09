use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CallSource {
    UserManual,
    Heartbeat { schedule_id: i32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiCallRequest {
    pub address: String,
    pub endpoint: String,
    pub payload: serde_json::Value,
    pub source: CallSource,
}

pub struct QueuedItem {
    pub req: ApiCallRequest,
    pub reply: Option<oneshot::Sender<Result<String, String>>>,
}

#[derive(Clone)]
pub struct AddressBatcher {
    queues: Arc<Mutex<HashMap<String, mpsc::Sender<QueuedItem>>>>,
    http_client: reqwest::Client,
}

impl AddressBatcher {
    pub fn new() -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to build reqwest client");

        Self {
            queues: Arc::new(Mutex::new(HashMap::new())),
            http_client,
        }
    }

    pub async fn enqueue(&self, item: QueuedItem) -> Result<(), String> {
        let address = item.req.address.clone();
        let tx = {
            let mut map = self.queues.lock().await;
            if let Some(existing_tx) = map.get(&address) {
                if !existing_tx.is_closed() {
                    existing_tx.clone()
                } else {
                    self.spawn_address_worker(&mut map, address)
                }
            } else {
                self.spawn_address_worker(&mut map, address)
            }
        };

        tx.send(item)
            .await
            .map_err(|_| "Address worker queue closed".to_string())
    }

    fn spawn_address_worker(
        &self,
        map: &mut HashMap<String, mpsc::Sender<QueuedItem>>,
        address: String,
    ) -> mpsc::Sender<QueuedItem> {
        let (tx, mut rx) = mpsc::channel::<QueuedItem>(256);
        map.insert(address.clone(), tx.clone());
        let client = self.http_client.clone();

        tokio::spawn(async move {
            let mut batch: Vec<QueuedItem> = Vec::new();
            let flush_window = Duration::from_millis(500);
            let max_batch_size = 20;

            loop {
                tokio::select! {
                    Some(item) = rx.recv() => {
                        batch.push(item);
                        if batch.len() >= max_batch_size {
                            Self::flush_batch(&client, &address, &mut batch).await;
                        }
                    }
                    _ = tokio::time::sleep(flush_window), if !batch.is_empty() => {
                        Self::flush_batch(&client, &address, &mut batch).await;
                    }
                    else => break,
                }
            }
        });

        tx
    }

    async fn flush_batch(
        client: &reqwest::Client,
        address: &str,
        batch: &mut Vec<QueuedItem>,
    ) {
        let items: Vec<QueuedItem> = batch.drain(..).collect();
        let payloads: Vec<serde_json::Value> = items
            .iter()
            .map(|i| i.req.payload.clone())
            .collect();

        let url = format!("{}/batch", address.trim_end_matches('/'));
        let res = client
            .post(&url)
            .json(&payloads)
            .send()
            .await
            .map(|r| format!("Dispatched {} calls -> HTTP {}", payloads.len(), r.status()))
            .map_err(|e| e.to_string());

        for item in items {
            if let Some(reply) = item.reply {
                let _ = reply.send(res.clone());
            }
        }
    }
}
