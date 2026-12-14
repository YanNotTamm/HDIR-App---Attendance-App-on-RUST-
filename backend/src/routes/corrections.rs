use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::services::notify::{notify_hr_and_admins, notify_user};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateCorrectionRequest {
    pub attendance_id: Option<i64>,
    pub target_date: String,
    pub check_type: String,
    pub requested_timestamp: String,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct ReviewCorrectionRequest {
    pub review_note: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CorrectionRow {
    pub id: i64,
    pub user_id: i64,
    pub user_name: String,
    pub employee_code: String,
    pub attendance_id: Option<i64>,
    pub target_date: String,
    pub check_type: String,
    pub requested_timestamp: String,
    pub reason: String,
    pub status: String,
    pub reviewed_by: Option<i64>,
    pub reviewed_at: Option<String>,
    pub review_note: Option<String>,
    pub created_at: String,
}

pub async fn create_correction(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateCorrectionRequest>,
) -> AppResult<Json<CorrectionRow>> {
    NaiveDate::parse_from_str(req.target_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format target_date harus YYYY-MM-DD"))?;
    let check_type = req.check_type.trim().to_lowercase();
    if check_type != "in" && check_type != "out" {
        return Err(AppError::bad_request("check_type harus 'in' atau 'out'"));
    }
    DateTime::parse_from_rfc3339(req.requested_timestamp.trim())
        .map_err(|_| AppError::bad_request("Format requested_timestamp harus RFC3339"))?;
    if req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Alasan koreksi wajib diisi"));
    }

    let res = sqlx::query(
        "INSERT INTO attendance_corrections (user_id, attendance_id, target_date, check_type, requested_timestamp, reason)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(auth.id)
    .bind(req.attendance_id)
    .bind(req.target_date.trim())
    .bind(&check_type)
    .bind(req.requested_timestamp.trim())
    .bind(req.reason.trim())
    .execute(&state.db)
    .await?;

    let id = res.last_insert_rowid();
    record_audit(&state.db, auth.id, "CREATE_CORRECTION", "correction", id, None).await;

    let user_name: String = sqlx::query_scalar("SELECT name FROM users WHERE id = ?")
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;

    notify_hr_and_admins(
        &state,
        "Pengajuan Koreksi Absen",
        &format!("{user_name} mengajukan koreksi absen tanggal {}", req.target_date),
        "approval",
    )
    .await;

    let row = fetch_correction(&state.db, id).await?;
    Ok(Json(row))
}

async fn fetch_correction(db: &sqlx::SqlitePool, id: i64) -> AppResult<CorrectionRow> {
    let row = sqlx::query_as::<_, CorrectionRow>(
        "SELECT c.id, c.user_id, u.name AS user_name, u.employee_code, c.attendance_id,
                c.target_date, c.check_type, c.requested_timestamp, c.reason, c.status,
                c.reviewed_by, c.reviewed_at, c.review_note, c.created_at
         FROM attendance_corrections c
         JOIN users u ON c.user_id = u.id
         WHERE c.id = ?",
    )
    .bind(id)
    .fetch_one(db)
    .await?;
    Ok(row)
}

pub async fn list_corrections(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<CorrectionRow>>> {
    let rows = if auth.is_hr_or_admin() {
        sqlx::query_as::<_, CorrectionRow>(
            "SELECT c.id, c.user_id, u.name AS user_name, u.employee_code, c.attendance_id,
                    c.target_date, c.check_type, c.requested_timestamp, c.reason, c.status,
                    c.reviewed_by, c.reviewed_at, c.review_note, c.created_at
             FROM attendance_corrections c
             JOIN users u ON c.user_id = u.id
             ORDER BY c.created_at DESC",
        )
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, CorrectionRow>(
            "SELECT c.id, c.user_id, u.name AS user_name, u.employee_code, c.attendance_id,
                    c.target_date, c.check_type, c.requested_timestamp, c.reason, c.status,
                    c.reviewed_by, c.reviewed_at, c.review_note, c.created_at
             FROM attendance_corrections c
             JOIN users u ON c.user_id = u.id
             WHERE c.user_id = ?
             ORDER BY c.created_at DESC",
        )
        .bind(auth.id)
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(rows))
}

pub async fn approve_correction(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<ReviewCorrectionRequest>>,
) -> AppResult<Json<CorrectionRow>> {
    auth.require_hr_or_admin()?;
    let existing = fetch_correction(&state.db, id).await?;
    if existing.status != "pending" {
        return Err(AppError::conflict("Koreksi absen sudah diproses"));
    }

    let now = Utc::now().to_rfc3339();
    let note = body.and_then(|b| b.0.review_note);
    let mut tx = state.db.begin().await?;

    sqlx::query(
        "UPDATE attendance_corrections SET status = 'approved', reviewed_by = ?, reviewed_at = ?, review_note = ? WHERE id = ?",
    )
    .bind(auth.id)
    .bind(&now)
    .bind(note.as_deref())
    .bind(id)
    .execute(&mut *tx)
    .await?;

    if let Some(att_id) = existing.attendance_id {
        sqlx::query("UPDATE attendances SET timestamp = ?, status = 'approved', approved_by = ?, approved_at = ? WHERE id = ?")
            .bind(&existing.requested_timestamp)
            .bind(auth.id)
            .bind(&now)
            .bind(att_id)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query(
            "INSERT INTO attendances (user_id, check_type, timestamp, local_date, latitude, longitude, distance_meters, mode, status, reason, approved_by, approved_at)
             VALUES (?, ?, ?, ?, 0.0, 0.0, 0.0, 'normal', 'approved', ?, ?, ?)",
        )
        .bind(existing.user_id)
        .bind(&existing.check_type)
        .bind(&existing.requested_timestamp)
        .bind(&existing.target_date)
        .bind(&existing.reason)
        .bind(auth.id)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    record_audit(&state.db, auth.id, "APPROVE_CORRECTION", "correction", id, None).await;
    notify_user(
        &state,
        existing.user_id,
        "Koreksi Absen Disetujui",
        &format!("Koreksi absen tanggal {} telah disetujui.", existing.target_date),
        "approval",
    )
    .await;

    Ok(Json(fetch_correction(&state.db, id).await?))
}

pub async fn reject_correction(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<ReviewCorrectionRequest>>,
) -> AppResult<Json<CorrectionRow>> {
    auth.require_hr_or_admin()?;
    let existing = fetch_correction(&state.db, id).await?;
    if existing.status != "pending" {
        return Err(AppError::conflict("Koreksi absen sudah diproses"));
    }

    let now = Utc::now().to_rfc3339();
    let note = body.and_then(|b| b.0.review_note);
    sqlx::query(
        "UPDATE attendance_corrections SET status = 'rejected', reviewed_by = ?, reviewed_at = ?, review_note = ? WHERE id = ?",
    )
    .bind(auth.id)
    .bind(&now)
    .bind(note.as_deref())
    .bind(id)
    .execute(&state.db)
    .await?;

    record_audit(&state.db, auth.id, "REJECT_CORRECTION", "correction", id, None).await;
    notify_user(
        &state,
        existing.user_id,
        "Koreksi Absen Ditolak",
        &format!("Koreksi absen tanggal {} ditolak.", existing.target_date),
        "approval",
    )
    .await;

    Ok(Json(fetch_correction(&state.db, id).await?))
}
