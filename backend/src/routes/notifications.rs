use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, sqlx::FromRow)]
pub struct NotificationRow {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: String,
    pub r#type: String,
    pub is_read: i64,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct PushSubKeys {
    pub p256dh: String,
    pub auth: String,
}

#[derive(Deserialize)]
pub struct PushSubscribeRequest {
    pub endpoint: String,
    pub keys: PushSubKeys,
}

pub async fn list_notifications(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let items = sqlx::query_as::<_, NotificationRow>(
        "SELECT id, user_id, title, body, type, is_read, created_at
         FROM notifications WHERE user_id = ?
         ORDER BY id DESC LIMIT 100",
    )
    .bind(auth.id)
    .fetch_all(&state.db)
    .await?;

    let unread_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notifications WHERE user_id = ? AND is_read = 0",
    )
    .bind(auth.id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "unread_count": unread_count,
        "items": items
    })))
}

pub async fn mark_read(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let res = sqlx::query("UPDATE notifications SET is_read = 1 WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Notifikasi tidak ditemukan"));
    }
    Ok(Json(json!({ "id": id, "is_read": true })))
}

pub async fn mark_all_read(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("UPDATE notifications SET is_read = 1 WHERE user_id = ? AND is_read = 0")
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "message": "Semua notifikasi ditandai sudah dibaca" })))
}

pub async fn subscribe_push(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<PushSubscribeRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if req.endpoint.trim().is_empty() {
        return Err(AppError::bad_request("Endpoint push tidak valid"));
    }
    sqlx::query(
        "INSERT INTO push_subscriptions (user_id, endpoint, p256dh, auth)
         VALUES (?, ?, ?, ?)
         ON CONFLICT(endpoint) DO UPDATE SET user_id = excluded.user_id, p256dh = excluded.p256dh, auth = excluded.auth",
    )
    .bind(auth.id)
    .bind(req.endpoint.trim())
    .bind(req.keys.p256dh.trim())
    .bind(req.keys.auth.trim())
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "subscribed": true })))
}
