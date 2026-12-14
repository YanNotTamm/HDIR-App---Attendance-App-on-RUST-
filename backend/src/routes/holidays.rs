use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, sqlx::FromRow)]
pub struct HolidayRow {
    pub id: i64,
    pub date: String,
    pub name: String,
    pub is_national: i64,
}

#[derive(Deserialize)]
pub struct HolidayPayload {
    pub date: String,
    pub name: String,
    pub is_national: Option<bool>,
}

pub async fn list_holidays(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<Vec<HolidayRow>>> {
    let rows = sqlx::query_as::<_, HolidayRow>(
        "SELECT id, date, name, is_national FROM holidays ORDER BY date ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn create_holiday(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<HolidayPayload>,
) -> AppResult<Json<HolidayRow>> {
    auth.require_hr_or_admin()?;
    NaiveDate::parse_from_str(req.date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format tanggal harus YYYY-MM-DD"))?;
    if req.name.trim().is_empty() {
        return Err(AppError::bad_request("Nama hari libur wajib diisi"));
    }

    let is_nat = if req.is_national.unwrap_or(true) { 1 } else { 0 };
    let res = sqlx::query("INSERT INTO holidays (date, name, is_national) VALUES (?, ?, ?)")
        .bind(req.date.trim())
        .bind(req.name.trim())
        .bind(is_nat)
        .execute(&state.db)
        .await?;
    let id = res.last_insert_rowid();

    record_audit(&state.db, auth.id, "CREATE_HOLIDAY", "holiday", id, None).await;
    let row = sqlx::query_as::<_, HolidayRow>(
        "SELECT id, date, name, is_national FROM holidays WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn delete_holiday(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_hr_or_admin()?;
    let res = sqlx::query("DELETE FROM holidays WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Hari libur tidak ditemukan"));
    }
    record_audit(&state.db, auth.id, "DELETE_HOLIDAY", "holiday", id, None).await;
    Ok(Json(json!({ "message": "Hari libur dihapus" })))
}
