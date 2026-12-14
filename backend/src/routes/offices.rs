use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::services::geo::validate_coordinates;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, sqlx::FromRow)]
pub struct OfficeRow {
    pub id: i64,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: i64,
    pub address: Option<String>,
    pub default_shift_id: Option<i64>,
}

#[derive(Deserialize)]
pub struct OfficePayload {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: i64,
    pub address: Option<String>,
    pub default_shift_id: Option<i64>,
}

pub async fn list_offices(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<Vec<OfficeRow>>> {
    let rows = sqlx::query_as::<_, OfficeRow>(
        "SELECT id, name, latitude, longitude, radius_meters, address, default_shift_id FROM offices ORDER BY id ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn create_office(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<OfficePayload>,
) -> AppResult<Json<OfficeRow>> {
    auth.require_hr_or_admin()?;
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Nama kantor wajib diisi"));
    }
    validate_coordinates(req.latitude, req.longitude)?;
    if req.radius_meters < 10 || req.radius_meters > 50_000 {
        return Err(AppError::bad_request("Radius geofence harus antara 10 - 50.000 meter"));
    }

    let res = sqlx::query(
        "INSERT INTO offices (name, latitude, longitude, radius_meters, address, default_shift_id)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(name)
    .bind(req.latitude)
    .bind(req.longitude)
    .bind(req.radius_meters)
    .bind(req.address.as_deref())
    .bind(req.default_shift_id)
    .execute(&state.db)
    .await?;
    let id = res.last_insert_rowid();

    record_audit(
        &state.db,
        auth.id,
        "CREATE_OFFICE",
        "office",
        id,
        Some(json!({ "name": name })),
    )
    .await;

    let row = sqlx::query_as::<_, OfficeRow>(
        "SELECT id, name, latitude, longitude, radius_meters, address, default_shift_id FROM offices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn update_office(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<OfficePayload>,
) -> AppResult<Json<OfficeRow>> {
    auth.require_hr_or_admin()?;
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Nama kantor wajib diisi"));
    }
    validate_coordinates(req.latitude, req.longitude)?;
    if req.radius_meters < 10 || req.radius_meters > 50_000 {
        return Err(AppError::bad_request("Radius geofence harus antara 10 - 50.000 meter"));
    }

    let res = sqlx::query(
        "UPDATE offices SET name = ?, latitude = ?, longitude = ?, radius_meters = ?, address = ?, default_shift_id = ?
         WHERE id = ?",
    )
    .bind(name)
    .bind(req.latitude)
    .bind(req.longitude)
    .bind(req.radius_meters)
    .bind(req.address.as_deref())
    .bind(req.default_shift_id)
    .bind(id)
    .execute(&state.db)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Kantor tidak ditemukan"));
    }

    record_audit(&state.db, auth.id, "UPDATE_OFFICE", "office", id, None).await;
    let row = sqlx::query_as::<_, OfficeRow>(
        "SELECT id, name, latitude, longitude, radius_meters, address, default_shift_id FROM offices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn delete_office(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_hr_or_admin()?;
    let res = sqlx::query("DELETE FROM offices WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Kantor tidak ditemukan"));
    }
    record_audit(&state.db, auth.id, "DELETE_OFFICE", "office", id, None).await;
    Ok(Json(json!({ "message": "Kantor dihapus" })))
}
