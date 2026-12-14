use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::services::face::decode_base64_image;
use crate::services::notify::{notify_hr_and_admins, notify_user};
use crate::services::schedule::count_working_days;
use crate::services::storage::save_bytes;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{Datelike, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashSet;

#[derive(Serialize, sqlx::FromRow)]
pub struct LeaveTypeRow {
    pub id: i64,
    pub name: String,
    pub default_annual_quota: f64,
    pub carry_over_allowed: i64,
    pub requires_attachment: i64,
}

#[derive(Deserialize)]
pub struct LeaveTypePayload {
    pub name: String,
    pub default_annual_quota: f64,
    pub carry_over_allowed: Option<bool>,
    pub requires_attachment: Option<bool>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct LeaveQuotaRow {
    pub id: i64,
    pub user_id: i64,
    pub leave_type_id: i64,
    pub leave_type_name: String,
    pub year: i64,
    pub quota_days: f64,
    pub used_days: f64,
    pub remaining_days: f64,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct LeaveRequestRow {
    pub id: i64,
    pub user_id: i64,
    pub user_name: String,
    pub employee_code: String,
    pub leave_type_id: i64,
    pub leave_type_name: String,
    pub start_date: String,
    pub end_date: String,
    pub day_type: String,
    pub total_days: f64,
    pub reason: String,
    pub attachment_url: Option<String>,
    pub status: String,
    pub approved_by: Option<i64>,
    pub approved_at: Option<String>,
    pub review_note: Option<String>,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct CreateLeaveRequest {
    pub leave_type_id: i64,
    pub start_date: String,
    pub end_date: String,
    pub day_type: Option<String>, // "full", "half_morning", "half_afternoon"
    pub reason: String,
    pub attachment_base64: Option<String>,
}

#[derive(Deserialize)]
pub struct QuotaQuery {
    pub year: Option<i32>,
    pub user_id: Option<i64>,
}

#[derive(Deserialize)]
pub struct LeaveDecisionRequest {
    pub note: Option<String>,
}

pub async fn list_leave_types(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<Vec<LeaveTypeRow>>> {
    let rows = sqlx::query_as::<_, LeaveTypeRow>(
        "SELECT id, name, default_annual_quota, carry_over_allowed, requires_attachment FROM leave_types ORDER BY id ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn create_leave_type(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<LeaveTypePayload>,
) -> AppResult<Json<LeaveTypeRow>> {
    auth.require_hr_or_admin()?;
    let name = req.name.trim();
    if name.is_empty() || req.default_annual_quota < 0.0 {
        return Err(AppError::bad_request("Nama dan kuota jenis cuti tidak valid"));
    }

    let res = sqlx::query(
        "INSERT INTO leave_types (name, default_annual_quota, carry_over_allowed, requires_attachment)
         VALUES (?, ?, ?, ?)",
    )
    .bind(name)
    .bind(req.default_annual_quota)
    .bind(if req.carry_over_allowed.unwrap_or(false) { 1 } else { 0 })
    .bind(if req.requires_attachment.unwrap_or(false) { 1 } else { 0 })
    .execute(&state.db)
    .await?;
    let id = res.last_insert_rowid();

    record_audit(&state.db, auth.id, "CREATE_LEAVE_TYPE", "leave_type", id, None).await;
    let row = sqlx::query_as::<_, LeaveTypeRow>(
        "SELECT id, name, default_annual_quota, carry_over_allowed, requires_attachment FROM leave_types WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn get_quotas(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<QuotaQuery>,
) -> AppResult<Json<Vec<LeaveQuotaRow>>> {
    let target_uid = match q.user_id {
        Some(uid) if uid != auth.id => {
            auth.require_hr_or_admin()?;
            uid
        }
        _ => auth.id,
    };
    let year = q.year.unwrap_or_else(|| Utc::now().year()) as i64;

    // Ensure quotas exist for all leave types for this user/year
    let types = sqlx::query_as::<_, LeaveTypeRow>(
        "SELECT id, name, default_annual_quota, carry_over_allowed, requires_attachment FROM leave_types",
    )
    .fetch_all(&state.db)
    .await?;

    for lt in types {
        sqlx::query(
            "INSERT OR IGNORE INTO leave_quotas (user_id, leave_type_id, year, quota_days, used_days)
             VALUES (?, ?, ?, ?, 0.0)",
        )
        .bind(target_uid)
        .bind(lt.id)
        .bind(year)
        .bind(lt.default_annual_quota)
        .execute(&state.db)
        .await?;
    }

    let rows = sqlx::query_as::<_, LeaveQuotaRow>(
        "SELECT q.id, q.user_id, q.leave_type_id, lt.name AS leave_type_name,
                q.year, q.quota_days, q.used_days, (q.quota_days - q.used_days) AS remaining_days
         FROM leave_quotas q
         JOIN leave_types lt ON q.leave_type_id = lt.id
         WHERE q.user_id = ? AND q.year = ?
         ORDER BY lt.id ASC",
    )
    .bind(target_uid)
    .bind(year)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(rows))
}

pub async fn create_leave_request(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateLeaveRequest>,
) -> AppResult<Json<LeaveRequestRow>> {
    let start = NaiveDate::parse_from_str(req.start_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format start_date harus YYYY-MM-DD"))?;
    let end = NaiveDate::parse_from_str(req.end_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format end_date harus YYYY-MM-DD"))?;
    if end < start {
        return Err(AppError::bad_request("Tanggal selesai tidak boleh sebelum tanggal mulai"));
    }
    if req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Alasan cuti wajib diisi"));
    }

    let day_type = req.day_type.as_deref().unwrap_or("full").trim();
    if day_type != "full" && day_type != "half_morning" && day_type != "half_afternoon" {
        return Err(AppError::bad_request("day_type harus full, half_morning, atau half_afternoon"));
    }
    if day_type != "full" && start != end {
        return Err(AppError::bad_request("Cuti setengah hari hanya boleh untuk 1 tanggal yang sama"));
    }

    let lt = sqlx::query_as::<_, LeaveTypeRow>(
        "SELECT id, name, default_annual_quota, carry_over_allowed, requires_attachment FROM leave_types WHERE id = ?",
    )
    .bind(req.leave_type_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::bad_request("Jenis cuti tidak ditemukan"))?;

    let attachment_url = if let Some(b64) = req.attachment_base64.as_deref().filter(|s| !s.trim().is_empty()) {
        let decoded = decode_base64_image(b64)?;
        Some(save_bytes(&state.config.upload_dir, "attachments", decoded.extension, &decoded.bytes)?)
    } else if lt.requires_attachment != 0 {
        return Err(AppError::bad_request(format!(
            "{} memerlukan lampiran (surat keterangan/dokter)",
            lt.name
        )));
    } else {
        None
    };

    let work_days: Option<String> = sqlx::query_scalar(
        "SELECT s.work_days FROM users u LEFT JOIN shifts s ON u.shift_id = s.id WHERE u.id = ?",
    )
    .bind(auth.id)
    .fetch_optional(&state.db)
    .await?
    .flatten();

    let holiday_rows: Vec<String> = sqlx::query_scalar("SELECT date FROM holidays")
        .fetch_all(&state.db)
        .await?;
    let holiday_set: HashSet<String> = holiday_rows.into_iter().collect();

    let total_days = if day_type == "full" {
        let d = count_working_days(
            start,
            end,
            work_days.as_deref().unwrap_or("1,2,3,4,5"),
            &holiday_set,
        );
        if d <= 0.0 {
            return Err(AppError::bad_request(
                "Rentang tanggal yang dipilih tidak memiliki hari kerja aktif",
            ));
        }
        d
    } else {
        0.5
    };

    let year = start.year() as i64;
    sqlx::query(
        "INSERT OR IGNORE INTO leave_quotas (user_id, leave_type_id, year, quota_days, used_days)
         VALUES (?, ?, ?, ?, 0.0)",
    )
    .bind(auth.id)
    .bind(lt.id)
    .bind(year)
    .bind(lt.default_annual_quota)
    .execute(&state.db)
    .await?;

    let remaining: f64 = sqlx::query_scalar(
        "SELECT (quota_days - used_days) FROM leave_quotas WHERE user_id = ? AND leave_type_id = ? AND year = ?",
    )
    .bind(auth.id)
    .bind(lt.id)
    .bind(year)
    .fetch_one(&state.db)
    .await?;

    if remaining < total_days {
        return Err(AppError::bad_request(format!(
            "Sisa kuota {} tidak mencukupi (sisa {remaining}, dibutuhkan {total_days})",
            lt.name
        )));
    }

    let res = sqlx::query(
        "INSERT INTO leave_requests (user_id, leave_type_id, start_date, end_date, day_type, total_days, reason, attachment_url)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(auth.id)
    .bind(lt.id)
    .bind(start.format("%Y-%m-%d").to_string())
    .bind(end.format("%Y-%m-%d").to_string())
    .bind(day_type)
    .bind(total_days)
    .bind(req.reason.trim())
    .bind(attachment_url.as_deref())
    .execute(&state.db)
    .await?;

    let id = res.last_insert_rowid();
    record_audit(
        &state.db,
        auth.id,
        "CREATE_LEAVE_REQUEST",
        "leave_request",
        id,
        Some(json!({ "total_days": total_days, "day_type": day_type })),
    )
    .await;

    let user_name: String = sqlx::query_scalar("SELECT name FROM users WHERE id = ?")
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;
    notify_hr_and_admins(
        &state,
        "Pengajuan Cuti Baru",
        &format!("{user_name} mengajukan {} ({total_days} hari)", lt.name),
        "approval",
    )
    .await;

    state.emit_event(
        "leave_created",
        None,
        Some("hr"),
        json!({ "id": id, "user_id": auth.id, "total_days": total_days }),
    );

    Ok(Json(fetch_leave_request(&state.db, id).await?))
}

async fn fetch_leave_request(db: &sqlx::SqlitePool, id: i64) -> AppResult<LeaveRequestRow> {
    let row = sqlx::query_as::<_, LeaveRequestRow>(
        "SELECT lr.id, lr.user_id, u.name AS user_name, u.employee_code,
                lr.leave_type_id, lt.name AS leave_type_name,
                lr.start_date, lr.end_date, lr.day_type, lr.total_days,
                lr.reason, lr.attachment_url, lr.status,
                lr.approved_by, lr.approved_at, lr.review_note, lr.created_at
         FROM leave_requests lr
         JOIN users u ON lr.user_id = u.id
         JOIN leave_types lt ON lr.leave_type_id = lt.id
         WHERE lr.id = ?",
    )
    .bind(id)
    .fetch_one(db)
    .await?;
    Ok(row)
}

pub async fn list_leaves(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<LeaveRequestRow>>> {
    let rows = if auth.is_hr_or_admin() {
        sqlx::query_as::<_, LeaveRequestRow>(
            "SELECT lr.id, lr.user_id, u.name AS user_name, u.employee_code,
                    lr.leave_type_id, lt.name AS leave_type_name,
                    lr.start_date, lr.end_date, lr.day_type, lr.total_days,
                    lr.reason, lr.attachment_url, lr.status,
                    lr.approved_by, lr.approved_at, lr.review_note, lr.created_at
             FROM leave_requests lr
             JOIN users u ON lr.user_id = u.id
             JOIN leave_types lt ON lr.leave_type_id = lt.id
             ORDER BY lr.created_at DESC",
        )
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, LeaveRequestRow>(
            "SELECT lr.id, lr.user_id, u.name AS user_name, u.employee_code,
                    lr.leave_type_id, lt.name AS leave_type_name,
                    lr.start_date, lr.end_date, lr.day_type, lr.total_days,
                    lr.reason, lr.attachment_url, lr.status,
                    lr.approved_by, lr.approved_at, lr.review_note, lr.created_at
             FROM leave_requests lr
             JOIN users u ON lr.user_id = u.id
             JOIN leave_types lt ON lr.leave_type_id = lt.id
             WHERE lr.user_id = ?
             ORDER BY lr.created_at DESC",
        )
        .bind(auth.id)
        .fetch_all(&state.db)
        .await?
    };
    Ok(Json(rows))
}

pub async fn approve_leave(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<LeaveDecisionRequest>>,
) -> AppResult<Json<LeaveRequestRow>> {
    auth.require_hr_or_admin()?;
    let note = body.and_then(|b| b.0.note);
    let existing = fetch_leave_request(&state.db, id).await?;

    if existing.status == "approved" {
        return Err(AppError::conflict("Pengajuan cuti sudah disetujui sebelumnya"));
    }

    let year = existing
        .start_date
        .split('-')
        .next()
        .and_then(|y| y.parse::<i64>().ok())
        .unwrap_or_else(|| Utc::now().year() as i64);

    let mut tx = state.db.begin().await?;

    let remaining: f64 = sqlx::query_scalar(
        "SELECT (quota_days - used_days) FROM leave_quotas WHERE user_id = ? AND leave_type_id = ? AND year = ?",
    )
    .bind(existing.user_id)
    .bind(existing.leave_type_id)
    .bind(year)
    .fetch_one(&mut *tx)
    .await?;

    if remaining < existing.total_days {
        return Err(AppError::bad_request("Saldo kuota cuti karyawan tidak mencukupi"));
    }

    sqlx::query(
        "UPDATE leave_quotas SET used_days = used_days + ? WHERE user_id = ? AND leave_type_id = ? AND year = ?",
    )
    .bind(existing.total_days)
    .bind(existing.user_id)
    .bind(existing.leave_type_id)
    .bind(year)
    .execute(&mut *tx)
    .await?;

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE leave_requests SET status = 'approved', approved_by = ?, approved_at = ?, review_note = ? WHERE id = ?",
    )
    .bind(auth.id)
    .bind(&now)
    .bind(note.as_deref())
    .bind(id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    record_audit(&state.db, auth.id, "APPROVE_LEAVE", "leave_request", id, None).await;
    notify_user(
        &state,
        existing.user_id,
        "Pengajuan Cuti Disetujui",
        &format!(
            "{} ({} s/d {}) telah disetujui.",
            existing.leave_type_name, existing.start_date, existing.end_date
        ),
        "approval",
    )
    .await;

    state.emit_event(
        "approval_updated",
        Some(existing.user_id),
        Some("hr"),
        json!({ "entity": "leave_request", "id": id, "status": "approved" }),
    );

    Ok(Json(fetch_leave_request(&state.db, id).await?))
}

pub async fn reject_leave(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<LeaveDecisionRequest>>,
) -> AppResult<Json<LeaveRequestRow>> {
    auth.require_hr_or_admin()?;
    let note = body.and_then(|b| b.0.note);
    let existing = fetch_leave_request(&state.db, id).await?;

    if existing.status == "rejected" {
        return Err(AppError::conflict("Pengajuan cuti sudah ditolak sebelumnya"));
    }

    let year = existing
        .start_date
        .split('-')
        .next()
        .and_then(|y| y.parse::<i64>().ok())
        .unwrap_or_else(|| Utc::now().year() as i64);

    let mut tx = state.db.begin().await?;

    // Refund quota if previously approved
    if existing.status == "approved" {
        sqlx::query(
            "UPDATE leave_quotas SET used_days = MAX(0.0, used_days - ?) WHERE user_id = ? AND leave_type_id = ? AND year = ?",
        )
        .bind(existing.total_days)
        .bind(existing.user_id)
        .bind(existing.leave_type_id)
        .bind(year)
        .execute(&mut *tx)
        .await?;
    }

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE leave_requests SET status = 'rejected', approved_by = ?, approved_at = ?, review_note = ? WHERE id = ?",
    )
    .bind(auth.id)
    .bind(&now)
    .bind(note.as_deref())
    .bind(id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    record_audit(&state.db, auth.id, "REJECT_LEAVE", "leave_request", id, None).await;
    notify_user(
        &state,
        existing.user_id,
        "Pengajuan Cuti Ditolak",
        &format!(
            "{} ({} s/d {}) ditolak.",
            existing.leave_type_name, existing.start_date, existing.end_date
        ),
        "approval",
    )
    .await;

    state.emit_event(
        "approval_updated",
        Some(existing.user_id),
        Some("hr"),
        json!({ "entity": "leave_request", "id": id, "status": "rejected" }),
    );

    Ok(Json(fetch_leave_request(&state.db, id).await?))
}
