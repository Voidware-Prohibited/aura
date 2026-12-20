#[cfg(feature = "ssr")]
use crate::proto::{
    control_frame, control_plane_client::ControlPlaneClient, ControlCommand, ControlFrame,
    EventBatch, OutboundEvent,
};
#[cfg(feature = "ssr")]
use dashmap::DashMap;
#[cfg(feature = "ssr")]
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};
#[cfg(feature = "ssr")]
use tokio::{sync::mpsc, time::MissedTickBehavior};
#[cfg(feature = "ssr")]
use tonic::transport::Channel;

#[cfg(feature = "ssr")]
pub type NodeId = String;

#[cfg(feature = "ssr")]
#[derive(Default)]
pub struct BackpressureMetrics {
    pub dropped_bulk_events: AtomicU64,
    pub sent_batches: AtomicU64,
}

#[cfg(feature = "ssr")]
pub struct NodeChannels {
    pub bulk_tx: mpsc::Sender<OutboundEvent>,
    pub priority_tx: mpsc::Sender<ControlCommand>,
    pub metrics: Arc<BackpressureMetrics>,
}

#[cfg(feature = "ssr")]
#[derive(Default)]
pub struct NodeDispatcher {
    nodes: DashMap<NodeId, NodeChannels>,
}

#[cfg(feature = "ssr")]
impl NodeDispatcher {
    pub fn register_node(
        &self,
        node_id: NodeId,
        stream_tx: mpsc::Sender<Result<ControlFrame, tonic::Status>>,
        unary_channel: Channel,
    ) {
        let (bulk_tx, mut bulk_rx) = mpsc::channel::<OutboundEvent>(1024);
        let (priority_tx, mut priority_rx) = mpsc::channel::<ControlCommand>(64);
        let metrics = Arc::new(BackpressureMetrics::default());
        let worker_metrics = metrics.clone();

        // 1. Bulk Micro-Batching Worker (flushes at 64 items OR every 10ms)
        tokio::spawn(async move {
            let mut buffer: Vec<OutboundEvent> = Vec::with_capacity(64);
            let mut ticker = tokio::time::interval(Duration::from_millis(10));
            ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

            loop {
                tokio::select! {
                    maybe_event = bulk_rx.recv() => {
                        match maybe_event {
                            Some(ev) => {
                                buffer.push(ev);
                                if buffer.len() >= 64 {
                                    let batch = std::mem::replace(&mut buffer, Vec::with_capacity(64));
                                    let frame = ControlFrame {
                                        payload: Some(control_frame::Payload::OutboundBatch(EventBatch { events: batch })),
                                    };
                                    if stream_tx.send(Ok(frame)).await.is_err() {
                                        break;
                                    }
                                    worker_metrics.sent_batches.fetch_add(1, Ordering::Relaxed);
                                }
                            }
                            None => break,
                        }
                    }
                    _ = ticker.tick() => {
                        if !buffer.is_empty() {
                            let batch = std::mem::replace(&mut buffer, Vec::with_capacity(64));
                            let frame = ControlFrame {
                                payload: Some(control_frame::Payload::OutboundBatch(EventBatch { events: batch })),
                            };
                            if stream_tx.send(Ok(frame)).await.is_err() {
                                break;
                            }
                            worker_metrics.sent_batches.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            }
        });

        // 2. Unbatched Priority Control Worker (dedicated unary RPC)
        tokio::spawn(async move {
            let mut client = ControlPlaneClient::new(unary_channel);
            while let Some(cmd) = priority_rx.recv().await {
                let _ = client.dispatch_control_command(cmd).await;
            }
        });

        self.nodes.insert(
            node_id,
            NodeChannels {
                bulk_tx,
                priority_tx,
                metrics,
            },
        );
    }

    pub fn enqueue_bulk(&self, node_id: &str, event: OutboundEvent) -> bool {
        if let Some(entry) = self.nodes.get(node_id) {
            if entry.bulk_tx.try_send(event).is_err() {
                entry.metrics.dropped_bulk_events.fetch_add(1, Ordering::Relaxed);
                return false;
            }
            return true;
        }
        false
    }

    pub async fn send_priority(&self, node_id: &str, cmd: ControlCommand) -> anyhow::Result<()> {
        let tx = self
            .nodes
            .get(node_id)
            .map(|e| e.priority_tx.clone())
            .ok_or_else(|| anyhow::anyhow!("Node not connected"))?;
        tx.send(cmd).await?;
        Ok(())
    }
}
