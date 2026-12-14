use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, sqlx::FromRow)]
pub struct ShiftRow {
    pub id: i64,
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    pub grace_minutes: i64,
    pub work_days: String,
    pub timezone: String,
    pub is_default: i64,
}

#[derive(Deserialize)]
pub struct ShiftPayload {
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    pub grace_minutes: Option<i64>,
    pub work_days: Option<String>,
    pub timezone: Option<String>,
    pub is_default: Option<bool>,
}

fn validate_shift_payload(req: &ShiftPayload) -> AppResult<()> {
    if req.name.trim().is_empty() {
        return Err(AppError::bad_request("Nama shift wajib diisi"));
    }
    NaiveTime::parse_from_str(req.start_time.trim(), "%H:%M")
        .map_err(|_| AppError::bad_request("Format start_time harus HH:MM"))?;
    NaiveTime::parse_from_str(req.end_time.trim(), "%H:%M")
        .map_err(|_| AppError::bad_request("Format end_time harus HH:MM"))?;
    Ok(())
}

pub async fn list_shifts(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<Vec<ShiftRow>>> {
    let rows = sqlx::query_as::<_, ShiftRow>(
        "SELECT id, name, start_time, end_time, grace_minutes, work_days, timezone, is_default
         FROM shifts ORDER BY is_default DESC, id ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn create_shift(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<ShiftPayload>,
) -> AppResult<Json<ShiftRow>> {
    auth.require_hr_or_admin()?;
    validate_shift_payload(&req)?;

    let is_def = if req.is_default.unwrap_or(false) { 1 } else { 0 };
    if is_def == 1 {
        sqlx::query("UPDATE shifts SET is_default = 0")
            .execute(&state.db)
            .await?;
    }

    let res = sqlx::query(
        "INSERT INTO shifts (name, start_time, end_time, grace_minutes, work_days, timezone, is_default)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(req.name.trim())
    .bind(req.start_time.trim())
    .bind(req.end_time.trim())
    .bind(req.grace_minutes.unwrap_or(15).clamp(0, 180))
    .bind(req.work_days.as_deref().unwrap_or("1,2,3,4,5"))
    .bind(req.timezone.as_deref().unwrap_or("Asia/Jakarta"))
    .bind(is_def)
    .execute(&state.db)
    .await?;
    let id = res.last_insert_rowid();

    record_audit(&state.db, auth.id, "CREATE_SHIFT", "shift", id, None).await;

    let row = sqlx::query_as::<_, ShiftRow>(
        "SELECT id, name, start_time, end_time, grace_minutes, work_days, timezone, is_default FROM shifts WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn update_shift(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<ShiftPayload>,
) -> AppResult<Json<ShiftRow>> {
    auth.require_hr_or_admin()?;
    validate_shift_payload(&req)?;

    let is_def = if req.is_default.unwrap_or(false) { 1 } else { 0 };
    if is_def == 1 {
        sqlx::query("UPDATE shifts SET is_default = 0")
            .execute(&state.db)
            .await?;
    }

    let res = sqlx::query(
        "UPDATE shifts SET name = ?, start_time = ?, end_time = ?, grace_minutes = ?, work_days = ?, timezone = ?, is_default = ?
         WHERE id = ?",
    )
    .bind(req.name.trim())
    .bind(req.start_time.trim())
    .bind(req.end_time.trim())
    .bind(req.grace_minutes.unwrap_or(15).clamp(0, 180))
    .bind(req.work_days.as_deref().unwrap_or("1,2,3,4,5"))
    .bind(req.timezone.as_deref().unwrap_or("Asia/Jakarta"))
    .bind(is_def)
    .bind(id)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Shift tidak ditemukan"));
    }

    record_audit(&state.db, auth.id, "UPDATE_SHIFT", "shift", id, None).await;
    let row = sqlx::query_as::<_, ShiftRow>(
        "SELECT id, name, start_time, end_time, grace_minutes, work_days, timezone, is_default FROM shifts WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn delete_shift(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_hr_or_admin()?;
    let res = sqlx::query("DELETE FROM shifts WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Shift tidak ditemukan"));
    }
    record_audit(&state.db, auth.id, "DELETE_SHIFT", "shift", id, None).await;
    Ok(Json(json!({ "message": "Shift dihapus" })))
}
