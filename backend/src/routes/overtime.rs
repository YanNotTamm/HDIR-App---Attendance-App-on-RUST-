use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::services::notify::{notify_hr_and_admins, notify_user};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use chrono::{NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize)]
pub struct CreateOvertimeRequest {
    pub work_date: String,
    pub start_time: String,
    pub end_time: String,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct ReviewOvertimeRequest {
    pub review_note: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct OvertimeRow {
    pub id: i64,
    pub user_id: i64,
    pub user_name: String,
    pub employee_code: String,
    pub work_date: String,
    pub start_time: String,
    pub end_time: String,
    pub duration_minutes: i64,
    pub reason: String,
    pub status: String,
    pub approved_by: Option<i64>,
    pub approved_at: Option<String>,
    pub review_note: Option<String>,
    pub created_at: String,
}

pub async fn create_overtime(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateOvertimeRequest>,
) -> AppResult<Json<OvertimeRow>> {
    NaiveDate::parse_from_str(req.work_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format work_date harus YYYY-MM-DD"))?;
    let t_start = NaiveTime::parse_from_str(req.start_time.trim(), "%H:%M")
        .map_err(|_| AppError::bad_request("Format start_time harus HH:MM"))?;
    let t_end = NaiveTime::parse_from_str(req.end_time.trim(), "%H:%M")
        .map_err(|_| AppError::bad_request("Format end_time harus HH:MM"))?;

    let mut mins = t_end.signed_duration_since(t_start).num_minutes();
    if mins <= 0 {
        mins += 24 * 60; // overnight shift overtime
    }
    if mins <= 0 || mins > 720 {
        return Err(AppError::bad_request("Durasi lembur harus antara 1 menit - 12 jam"));
    }
    if req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Alasan lembur wajib diisi"));
    }

    let res = sqlx::query(
        "INSERT INTO overtime_requests (user_id, work_date, start_time, end_time, duration_minutes, reason)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(auth.id)
    .bind(req.work_date.trim())
    .bind(req.start_time.trim())
    .bind(req.end_time.trim())
    .bind(mins)
    .bind(req.reason.trim())
    .execute(&state.db)
    .await?;

    let id = res.last_insert_rowid();
    record_audit(
        &state.db,
        auth.id,
        "CREATE_OVERTIME",
        "overtime_request",
        id,
        Some(json!({ "duration_minutes": mins })),
    )
    .await;

    let user_name: String = sqlx::query_scalar("SELECT name FROM users WHERE id = ?")
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;
    notify_hr_and_admins(
        &state,
        "Pengajuan Lembur Baru",
        &format!("{user_name} mengajukan lembur tanggal {} ({mins} menit)", req.work_date),
        "approval",
    )
    .await;

    Ok(Json(fetch_overtime(&state.db, id).await?))
}

async fn fetch_overtime(db: &sqlx::SqlitePool, id: i64) -> AppResult<OvertimeRow> {
    let row = sqlx::query_as::<_, OvertimeRow>(
        "SELECT o.id, o.user_id, u.name AS user_name, u.employee_code,
                o.work_date, o.start_time, o.end_time, o.duration_minutes,
                o.reason, o.status, o.approved_by, o.approved_at, o.review_note, o.created_at
         FROM overtime_requests o
         JOIN users u ON o.user_id = u.id
         WHERE o.id = ?",
    )
    .bind(id)
    .fetch_one(db)
    .await?;
    Ok(row)
}

pub async fn list_overtime(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<OvertimeRow>>> {
    let rows = if auth.is_hr_or_admin() {
        sqlx::query_as::<_, OvertimeRow>(
            "SELECT o.id, o.user_id, u.name AS user_name, u.employee_code,
                    o.work_date, o.start_time, o.end_time, o.duration_minutes,
                    o.reason, o.status, o.approved_by, o.approved_at, o.review_note, o.created_at
             FROM overtime_requests o
             JOIN users u ON o.user_id = u.id
             ORDER BY o.created_at DESC",
        )
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, OvertimeRow>(
            "SELECT o.id, o.user_id, u.name AS user_name, u.employee_code,
                    o.work_date, o.start_time, o.end_time, o.duration_minutes,
                    o.reason, o.status, o.approved_by, o.approved_at, o.review_note, o.created_at
             FROM overtime_requests o
             JOIN users u ON o.user_id = u.id
             WHERE o.user_id = ?
             ORDER BY o.created_at DESC",
        )
        .bind(auth.id)
        .fetch_all(&state.db)
        .await?
    };
    Ok(Json(rows))
}

pub async fn approve_overtime(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<ReviewOvertimeRequest>>,
) -> AppResult<Json<OvertimeRow>> {
    decide_overtime(state, auth, id, "approved", body.and_then(|b| b.0.review_note)).await
}

pub async fn reject_overtime(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<ReviewOvertimeRequest>>,
) -> AppResult<Json<OvertimeRow>> {
    decide_overtime(state, auth, id, "rejected", body.and_then(|b| b.0.review_note)).await
}

async fn decide_overtime(
    state: AppState,
    auth: AuthUser,
    id: i64,
    new_status: &str,
    note: Option<String>,
) -> AppResult<Json<OvertimeRow>> {
    auth.require_hr_or_admin()?;
    let existing = fetch_overtime(&state.db, id).await?;
    if existing.status != "pending" {
        return Err(AppError::conflict("Pengajuan lembur sudah diproses"));
    }

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE overtime_requests SET status = ?, approved_by = ?, approved_at = ?, review_note = ? WHERE id = ?",
    )
    .bind(new_status)
    .bind(auth.id)
    .bind(&now)
    .bind(note.as_deref())
    .bind(id)
    .execute(&state.db)
    .await?;

    let action = if new_status == "approved" {
        "APPROVE_OVERTIME"
    } else {
        "REJECT_OVERTIME"
    };
    record_audit(&state.db, auth.id, action, "overtime_request", id, None).await;

    notify_user(
        &state,
        existing.user_id,
        &format!("Pengajuan Lembur {}", if new_status == "approved" { "Disetujui" } else { "Ditolak" }),
        &format!("Lembur tanggal {} telah {}.", existing.work_date, if new_status == "approved" { "disetujui" } else { "ditolak" }),
        "approval",
    )
    .await;

    Ok(Json(fetch_overtime(&state.db, id).await?))
}
