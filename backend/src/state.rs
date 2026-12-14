use crate::config::Config;
use crate::middleware::rate_limit::RateLimiter;
use serde::Serialize;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::broadcast;

#[derive(Clone, Debug, Serialize)]
pub struct RealtimeEvent {
    pub event_type: String,
    pub target_user_id: Option<i64>,
    pub target_role: Option<String>,
    pub payload: serde_json::Value,
    pub timestamp: String,
}

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub config: Arc<Config>,
    pub rate_limiter: RateLimiter,
    pub events_tx: broadcast::Sender<RealtimeEvent>,
}

impl AppState {
    pub fn new(db: SqlitePool, config: Config) -> Self {
        let rate_limiter = RateLimiter::new(
            config.rate_limit_per_min,
            config.login_rate_limit_per_min,
        );
        let (events_tx, _) = broadcast::channel(256);
        Self {
            db,
            config: Arc::new(config),
            rate_limiter,
            events_tx,
        }
    }

    pub fn emit_event(
        &self,
        event_type: &str,
        target_user_id: Option<i64>,
        target_role: Option<&str>,
        payload: serde_json::Value,
    ) {
        let ev = RealtimeEvent {
            event_type: event_type.to_string(),
            target_user_id,
            target_role: target_role.map(|s| s.to_string()),
            payload,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };
        let _ = self.events_tx.send(ev);
    }
}
