use crate::error::{AppError, AppResult};
use crate::middleware::auth::decode_access_token;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::header::AUTHORIZATION;
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::stream::Stream;
use serde::Deserialize;
use std::convert::Infallible;
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

#[derive(Deserialize)]
pub struct EventsQuery {
    pub token: Option<String>,
}

pub async fn stream_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<EventsQuery>,
) -> AppResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    let token = if let Some(t) = q.token.as_deref().filter(|s| !s.trim().is_empty()) {
        t.trim().to_string()
    } else {
        headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .map(str::to_string)
            .ok_or_else(|| AppError::unauthorized("Token diperlukan untuk SSE stream"))?
    };

    let claims = decode_access_token(&token, &state.config.jwt_secret)?;
    let uid = claims.sub;
    let role = claims.role;
    let rx = state.events_tx.subscribe();

    let stream = BroadcastStream::new(rx).filter_map(move |msg| {
        let ev = match msg {
            Ok(ev) => ev,
            Err(_) => return None,
        };
        let user_match = ev.target_user_id.is_some_and(|t| t == uid);
        let role_match = ev
            .target_role
            .as_deref()
            .is_some_and(|r| r == role || (r == "hr" && role == "admin"));
        let broadcast_all = ev.target_user_id.is_none() && ev.target_role.is_none();

        if user_match || role_match || broadcast_all {
            let data = serde_json::to_string(&ev).unwrap_or_default();
            Some(Ok(Event::default().event(ev.event_type).data(data)))
        } else {
            None
        }
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(20))))
}
