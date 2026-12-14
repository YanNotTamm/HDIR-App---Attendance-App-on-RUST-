use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, sqlx::FromRow)]
pub struct DeviceRow {
    pub id: i64,
    pub user_id: i64,
    pub device_uid: String,
    pub device_name: Option<String>,
    pub platform: Option<String>,
    pub is_active: i64,
    pub last_seen_at: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct BindDeviceRequest {
    pub device_uid: String,
    pub device_name: Option<String>,
    pub platform: Option<String>,
}

#[derive(Deserialize)]
pub struct IsBoundQuery {
    pub device_uid: String,
}

pub async fn bind_device(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<BindDeviceRequest>,
) -> AppResult<Json<DeviceRow>> {
    let uid = req.device_uid.trim();
    if uid.is_empty() || uid.len() > 128 {
        return Err(AppError::bad_request("device_uid tidak valid"));
    }

    sqlx::query(
        "INSERT INTO devices (user_id, device_uid, device_name, platform, is_active, last_seen_at)
         VALUES (?, ?, ?, ?, 1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
         ON CONFLICT(user_id, device_uid) DO UPDATE SET
           device_name = COALESCE(excluded.device_name, devices.device_name),
           platform = COALESCE(excluded.platform, devices.platform),
           is_active = 1,
           last_seen_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
    )
    .bind(auth.id)
    .bind(uid)
    .bind(req.device_name.as_deref())
    .bind(req.platform.as_deref())
    .execute(&state.db)
    .await?;

    let row = sqlx::query_as::<_, DeviceRow>(
        "SELECT id, user_id, device_uid, device_name, platform, is_active, last_seen_at, created_at
         FROM devices WHERE user_id = ? AND device_uid = ?",
    )
    .bind(auth.id)
    .bind(uid)
    .fetch_one(&state.db)
    .await?;

    record_audit(
        &state.db,
        auth.id,
        "BIND_DEVICE",
        "device",
        row.id,
        Some(json!({ "device_uid": uid })),
    )
    .await;

    Ok(Json(row))
}

pub async fn list_my_devices(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<DeviceRow>>> {
    let rows = sqlx::query_as::<_, DeviceRow>(
        "SELECT id, user_id, device_uid, device_name, platform, is_active, last_seen_at, created_at
         FROM devices WHERE user_id = ? ORDER BY last_seen_at DESC",
    )
    .bind(auth.id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn is_bound(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<IsBoundQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let bound: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM devices WHERE user_id = ? AND device_uid = ? AND is_active = 1",
    )
    .bind(auth.id)
    .bind(q.device_uid.trim())
    .fetch_optional(&state.db)
    .await?;

    let enforce: String =
        sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'enforce_device_binding'")
            .fetch_optional(&state.db)
            .await?
            .unwrap_or_else(|| "false".to_string());

    Ok(Json(json!({
        "is_bound": bound.is_some(),
        "enforce_device_binding": enforce == "true"
    })))
}

pub async fn revoke_device(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let res = if auth.is_hr_or_admin() {
        sqlx::query("DELETE FROM devices WHERE id = ?")
            .bind(id)
            .execute(&state.db)
            .await?
    } else {
        sqlx::query("DELETE FROM devices WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(auth.id)
            .execute(&state.db)
            .await?
    };

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Perangkat tidak ditemukan"));
    }

    record_audit(&state.db, auth.id, "REVOKE_DEVICE", "device", id, None).await;
    Ok(Json(json!({ "message": "Perangkat berhasil dihapus" })))
}
