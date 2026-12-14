use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::routes::face::get_face_threshold;
use crate::services::audit::record_audit;
use crate::services::face::{
    compute_liveness_score, decode_base64_image, euclidean_distance, extract_descriptor,
};
use crate::services::geo::{haversine_distance_meters, validate_coordinates};
use crate::services::notify::{notify_hr_and_admins, notify_user};
use crate::services::schedule::{compute_early_leave_minutes, compute_late_minutes, local_date_for};
use crate::services::storage::save_bytes;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize)]
pub struct CheckAttendanceRequest {
    pub check_type: String, // "in" or "out"
    pub latitude: f64,
    pub longitude: f64,
    pub photo_base64: Option<String>,
    pub liveness_frame_base64: Option<String>,
    pub reason: Option<String>,
    pub device_uid: Option<String>,
    pub offline_synced: Option<bool>,
    pub offline_timestamp: Option<String>,
}

#[derive(Deserialize)]
pub struct HistoryQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    pub user_id: Option<i64>,
}

#[derive(Deserialize)]
pub struct ApprovalDecisionRequest {
    pub note: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AttendanceRow {
    pub id: i64,
    pub user_id: i64,
    pub user_name: String,
    pub employee_code: String,
    pub check_type: String,
    pub timestamp: String,
    pub local_date: String,
    pub latitude: f64,
    pub longitude: f64,
    pub distance_meters: Option<f64>,
    pub mode: String,
    pub photo_url: Option<String>,
    pub face_match_score: Option<f64>,
    pub liveness_score: Option<f64>,
    pub device_uid: Option<String>,
    pub status: String,
    pub reason: Option<String>,
    pub late_minutes: i64,
    pub early_leave_minutes: i64,
    pub approved_by: Option<i64>,
    pub approved_at: Option<String>,
    pub offline_synced: i64,
}

async fn get_setting(db: &sqlx::SqlitePool, key: &str, default: &str) -> String {
    sqlx::query_scalar::<_, String>("SELECT value FROM app_settings WHERE key = ?")
        .bind(key)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| default.to_string())
}

pub async fn check_attendance(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CheckAttendanceRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let check_type = req.check_type.trim().to_lowercase();
    if check_type != "in" && check_type != "out" {
        return Err(AppError::bad_request("check_type harus 'in' atau 'out'"));
    }

    validate_coordinates(req.latitude, req.longitude)?;

    // Determine timestamp (supports offline queue replay within 48h)
    let is_offline = req.offline_synced.unwrap_or(false);
    let event_ts: DateTime<Utc> = if is_offline {
        let raw_ts = req
            .offline_timestamp
            .as_deref()
            .ok_or_else(|| AppError::bad_request("offline_timestamp wajib saat offline_synced=true"))?;
        let parsed = DateTime::parse_from_rfc3339(raw_ts)
            .map_err(|_| AppError::bad_request("Format offline_timestamp tidak valid"))?
            .with_timezone(&Utc);
        let now = Utc::now();
        if parsed > now + Duration::minutes(5) {
            return Err(AppError::bad_request("Timestamp offline tidak boleh di masa depan"));
        }
        if now - parsed > Duration::hours(48) {
            return Err(AppError::bad_request("Data absen offline melewati batas 48 jam"));
        }
        parsed
    } else {
        Utc::now()
    };

    // Load user context (office, shift, face embedding)
    #[derive(sqlx::FromRow)]
    struct UserContext {
        name: String,
        face_embedding: Option<String>,
        office_lat: Option<f64>,
        office_lon: Option<f64>,
        office_radius: Option<i64>,
        shift_start: Option<String>,
        shift_end: Option<String>,
        shift_grace: Option<i64>,
        shift_tz: Option<String>,
    }

    let ctx = sqlx::query_as::<_, UserContext>(
        "SELECT u.name, u.face_embedding,
                o.latitude AS office_lat, o.longitude AS office_lon, o.radius_meters AS office_radius,
                s.start_time AS shift_start, s.end_time AS shift_end,
                s.grace_minutes AS shift_grace, s.timezone AS shift_tz
         FROM users u
         LEFT JOIN offices o ON u.office_id = o.id
         LEFT JOIN shifts s ON u.shift_id = s.id
         WHERE u.id = ?",
    )
    .bind(auth.id)
    .fetch_one(&state.db)
    .await?;

    // Check device binding enforcement if enabled
    let enforce_device = get_setting(&state.db, "enforce_device_binding", "false").await == "true";
    if enforce_device {
        let uid = req
            .device_uid
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::forbidden("Device UID wajib karena device binding aktif"))?;

        let is_bound: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM devices WHERE user_id = ? AND device_uid = ? AND is_active = 1",
        )
        .bind(auth.id)
        .bind(uid)
        .fetch_optional(&state.db)
        .await?;

        if is_bound.is_none() {
            return Err(AppError::forbidden(
                "Perangkat belum terdaftar (device binding aktif). Daftarkan di menu Profil.",
            ));
        }
    }

    let tz = ctx.shift_tz.as_deref().unwrap_or("Asia/Jakarta");
    let local_date = local_date_for(event_ts, tz);

    // Enforce single check-in per local_date and check-in before check-out
    let existing_in: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM attendances WHERE user_id = ? AND local_date = ? AND check_type = 'in' AND status != 'rejected'",
    )
    .bind(auth.id)
    .bind(&local_date)
    .fetch_optional(&state.db)
    .await?;

    if check_type == "in" && existing_in.is_some() {
        return Err(AppError::conflict("Anda sudah melakukan check-in hari ini"));
    }
    if check_type == "out" && existing_in.is_none() {
        return Err(AppError::bad_request("Anda belum melakukan check-in hari ini"));
    }

    let existing_out: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM attendances WHERE user_id = ? AND local_date = ? AND check_type = 'out' AND status != 'rejected'",
    )
    .bind(auth.id)
    .bind(&local_date)
    .fetch_optional(&state.db)
    .await?;
    if check_type == "out" && existing_out.is_some() {
        return Err(AppError::conflict("Anda sudah melakukan check-out hari ini"));
    }

    // Geofence evaluation
    let (distance_meters, mode, status) = match (ctx.office_lat, ctx.office_lon, ctx.office_radius) {
        (Some(olat), Some(olon), Some(radius)) => {
            let dist = haversine_distance_meters(req.latitude, req.longitude, olat, olon);
            if dist <= radius as f64 {
                (Some(dist), "normal", "approved")
            } else {
                (Some(dist), "remote", "pending")
            }
        }
        _ => (None, "remote", "pending"),
    };

    if mode == "remote" && req.reason.as_deref().map(str::trim).unwrap_or("").is_empty() {
        return Err(AppError::bad_request(
            "Anda berada di luar radius kantor. Alasan absen jarak jauh wajib diisi.",
        ));
    }

    // Face verification & optional liveness
    let require_face = get_setting(&state.db, "require_face_on_checkin", "true").await == "true";
    let require_liveness = get_setting(&state.db, "require_liveness", "false").await == "true";
    let threshold = get_face_threshold(&state.db).await;

    let mut photo_url: Option<String> = None;
    let mut face_match_score: Option<f64> = None;
    let mut liveness_score: Option<f64> = None;
    let mut face_verified = false;

    if let Some(photo_b64) = req.photo_base64.as_deref().filter(|s| !s.trim().is_empty()) {
        let decoded = decode_base64_image(photo_b64)?;

        if check_type == "in" || ctx.face_embedding.as_deref().is_some_and(|s| !s.is_empty()) {
            let stored_json = ctx
                .face_embedding
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| {
                    AppError::bad_request(
                        "Wajah belum didaftarkan. Silakan daftarkan wajah di menu Profil terlebih dahulu.",
                    )
                })?;

            let stored_desc: Vec<f64> = serde_json::from_str(stored_json)
                .map_err(|_| AppError::internal("Data wajah tersimpan tidak valid"))?;
            let live_desc = extract_descriptor(&decoded.image);
            let dist = euclidean_distance(&stored_desc, &live_desc)?;
            face_match_score = Some(dist);

            if dist > threshold {
                return Err(AppError::bad_request(format!(
                    "Verifikasi wajah gagal (jarak {dist:.3} > ambang {threshold:.2}). Pastikan pencahayaan cukup."
                )));
            }
            face_verified = true;
        }

        if let Some(frame2_b64) = req
            .liveness_frame_base64
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            let decoded2 = decode_base64_image(frame2_b64)?;
            let lscore = compute_liveness_score(&decoded.image, &decoded2.image);
            liveness_score = Some(lscore);
            if require_liveness && lscore < 0.015 {
                return Err(AppError::bad_request(
                    "Deteksi keaktifan (liveness) gagal — terdeteksi gambar statis/foto ulang.",
                ));
            }
        } else if require_liveness && check_type == "in" {
            return Err(AppError::bad_request(
                "Deteksi keaktifan wajah (2 frame) wajib diaktifkan untuk check-in",
            ));
        }

        let saved_rel = save_bytes(
            &state.config.upload_dir,
            "selfies",
            decoded.extension,
            &decoded.bytes,
        )?;
        photo_url = Some(saved_rel);
    } else if check_type == "in" && require_face {
        return Err(AppError::bad_request("Foto selfie wajib diambil untuk check-in"));
    }

    // Shift late / early leave calculations
    let late_minutes = if check_type == "in" {
        compute_late_minutes(
            event_ts,
            ctx.shift_start.as_deref().unwrap_or("08:00"),
            ctx.shift_grace.unwrap_or(15),
            tz,
        )
    } else {
        0
    };

    let early_leave_minutes = if check_type == "out" {
        compute_early_leave_minutes(event_ts, ctx.shift_end.as_deref().unwrap_or("17:00"), tz)
    } else {
        0
    };

    let ts_str = event_ts.to_rfc3339();
    let res = sqlx::query(
        "INSERT INTO attendances (
            user_id, check_type, timestamp, local_date, latitude, longitude,
            distance_meters, mode, photo_url, face_match_score, liveness_score,
            device_uid, status, reason, late_minutes, early_leave_minutes, offline_synced
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(auth.id)
    .bind(&check_type)
    .bind(&ts_str)
    .bind(&local_date)
    .bind(req.latitude)
    .bind(req.longitude)
    .bind(distance_meters)
    .bind(mode)
    .bind(photo_url.as_deref())
    .bind(face_match_score)
    .bind(liveness_score)
    .bind(req.device_uid.as_deref())
    .bind(status)
    .bind(req.reason.as_deref().map(str::trim))
    .bind(late_minutes)
    .bind(early_leave_minutes)
    .bind(if is_offline { 1 } else { 0 })
    .execute(&state.db)
    .await?;

    let att_id = res.last_insert_rowid();

    record_audit(
        &state.db,
        auth.id,
        if check_type == "in" { "CHECK_IN" } else { "CHECK_OUT" },
        "attendance",
        att_id,
        Some(json!({ "mode": mode, "status": status, "distance_meters": distance_meters })),
    )
    .await;

    if mode == "remote" {
        notify_hr_and_admins(
            &state,
            "Pengajuan Absen Jarak Jauh",
            &format!(
                "{} melakukan check-{} jarak jauh ({})",
                ctx.name,
                check_type,
                req.reason.as_deref().unwrap_or("-")
            ),
            "approval",
        )
        .await;
    }

    state.emit_event(
        "attendance_created",
        None,
        Some("hr"),
        json!({
            "id": att_id,
            "user_id": auth.id,
            "user_name": ctx.name,
            "check_type": check_type,
            "mode": mode,
            "status": status,
            "local_date": local_date
        }),
    );

    Ok(Json(json!({
        "id": att_id,
        "check_type": check_type,
        "timestamp": ts_str,
        "local_date": local_date,
        "distance_meters": distance_meters,
        "mode": mode,
        "status": status,
        "face_verified": face_verified,
        "face_match_score": face_match_score,
        "liveness_score": liveness_score,
        "late_minutes": late_minutes,
        "early_leave_minutes": early_leave_minutes,
        "photo_url": photo_url
    })))
}

pub async fn my_today(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let tz: Option<String> = sqlx::query_scalar(
        "SELECT s.timezone FROM users u LEFT JOIN shifts s ON u.shift_id = s.id WHERE u.id = ?",
    )
    .bind(auth.id)
    .fetch_optional(&state.db)
    .await?
    .flatten();
    let local_date = local_date_for(Utc::now(), tz.as_deref().unwrap_or("Asia/Jakarta"));

    let rows = sqlx::query_as::<_, AttendanceRow>(
        "SELECT a.id, a.user_id, u.name AS user_name, u.employee_code, a.check_type,
                a.timestamp, a.local_date, a.latitude, a.longitude, a.distance_meters,
                a.mode, a.photo_url, a.face_match_score, a.liveness_score, a.device_uid,
                a.status, a.reason, a.late_minutes, a.early_leave_minutes,
                a.approved_by, a.approved_at, a.offline_synced
         FROM attendances a
         JOIN users u ON a.user_id = u.id
         WHERE a.user_id = ? AND a.local_date = ?
         ORDER BY a.id ASC",
    )
    .bind(auth.id)
    .bind(&local_date)
    .fetch_all(&state.db)
    .await?;

    let check_in = rows.iter().find(|r| r.check_type == "in" && r.status != "rejected");
    let check_out = rows.iter().find(|r| r.check_type == "out" && r.status != "rejected");

    Ok(Json(json!({
        "local_date": local_date,
        "checked_in": check_in.is_some(),
        "checked_out": check_out.is_some(),
        "check_in": check_in,
        "check_out": check_out,
        "records": rows
    })))
}

pub async fn history(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<HistoryQuery>,
) -> AppResult<Json<Vec<AttendanceRow>>> {
    let target_uid = match q.user_id {
        Some(uid) if uid != auth.id => {
            auth.require_hr_or_admin()?;
            Some(uid)
        }
        Some(uid) => Some(uid),
        None if auth.is_hr_or_admin() => None,
        None => Some(auth.id),
    };

    let mut sql = String::from(
        "SELECT a.id, a.user_id, u.name AS user_name, u.employee_code, a.check_type,
                a.timestamp, a.local_date, a.latitude, a.longitude, a.distance_meters,
                a.mode, a.photo_url, a.face_match_score, a.liveness_score, a.device_uid,
                a.status, a.reason, a.late_minutes, a.early_leave_minutes,
                a.approved_by, a.approved_at, a.offline_synced
         FROM attendances a
         JOIN users u ON a.user_id = u.id
         WHERE 1=1",
    );
    if target_uid.is_some() {
        sql.push_str(" AND a.user_id = ?");
    }
    if q.from.is_some() {
        sql.push_str(" AND a.local_date >= ?");
    }
    if q.to.is_some() {
        sql.push_str(" AND a.local_date <= ?");
    }
    sql.push_str(" ORDER BY a.timestamp DESC LIMIT 200");

    let mut query = sqlx::query_as::<_, AttendanceRow>(&sql);
    if let Some(uid) = target_uid {
        query = query.bind(uid);
    }
    if let Some(from) = q.from {
        query = query.bind(from);
    }
    if let Some(to) = q.to {
        query = query.bind(to);
    }

    let rows = query.fetch_all(&state.db).await?;
    Ok(Json(rows))
}

pub async fn pending_remote(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<AttendanceRow>>> {
    auth.require_hr_or_admin()?;
    let rows = sqlx::query_as::<_, AttendanceRow>(
        "SELECT a.id, a.user_id, u.name AS user_name, u.employee_code, a.check_type,
                a.timestamp, a.local_date, a.latitude, a.longitude, a.distance_meters,
                a.mode, a.photo_url, a.face_match_score, a.liveness_score, a.device_uid,
                a.status, a.reason, a.late_minutes, a.early_leave_minutes,
                a.approved_by, a.approved_at, a.offline_synced
         FROM attendances a
         JOIN users u ON a.user_id = u.id
         WHERE a.status = 'pending'
         ORDER BY a.timestamp DESC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn today_summary(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_hr_or_admin()?;
    let today = local_date_for(Utc::now(), "Asia/Jakarta");

    let total_active: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE status = 'active'")
            .fetch_one(&state.db)
            .await?;

    let checked_in_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT user_id) FROM attendances
         WHERE local_date = ? AND check_type = 'in' AND status != 'rejected'",
    )
    .bind(&today)
    .fetch_one(&state.db)
    .await?;

    let late_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT user_id) FROM attendances
         WHERE local_date = ? AND check_type = 'in' AND late_minutes > 0 AND status != 'rejected'",
    )
    .bind(&today)
    .fetch_one(&state.db)
    .await?;

    let remote_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT user_id) FROM attendances
         WHERE local_date = ? AND check_type = 'in' AND mode = 'remote' AND status != 'rejected'",
    )
    .bind(&today)
    .fetch_one(&state.db)
    .await?;

    let pending_remote_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM attendances WHERE status = 'pending'")
            .fetch_one(&state.db)
            .await?;
    let pending_leaves_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM leave_requests WHERE status = 'pending'")
            .fetch_one(&state.db)
            .await?;
    let pending_overtime_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM overtime_requests WHERE status = 'pending'")
            .fetch_one(&state.db)
            .await?;
    let pending_corrections_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM attendance_corrections WHERE status = 'pending'")
            .fetch_one(&state.db)
            .await?;

    Ok(Json(json!({
        "date": today,
        "total_active_employees": total_active,
        "present_today": checked_in_today,
        "late_today": late_today,
        "remote_today": remote_today,
        "pending_approvals": {
            "remote_attendance": pending_remote_count,
            "leaves": pending_leaves_count,
            "overtime": pending_overtime_count,
            "corrections": pending_corrections_count,
            "total": pending_remote_count + pending_leaves_count + pending_overtime_count + pending_corrections_count
        }
    })))
}

pub async fn approve_remote(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<ApprovalDecisionRequest>>,
) -> AppResult<Json<serde_json::Value>> {
    decide_remote(state, auth, id, "approved", body.and_then(|b| b.0.note)).await
}

pub async fn reject_remote(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    body: Option<Json<ApprovalDecisionRequest>>,
) -> AppResult<Json<serde_json::Value>> {
    decide_remote(state, auth, id, "rejected", body.and_then(|b| b.0.note)).await
}

async fn decide_remote(
    state: AppState,
    auth: AuthUser,
    id: i64,
    new_status: &str,
    note: Option<String>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_hr_or_admin()?;

    #[derive(sqlx::FromRow)]
    struct RowInfo {
        user_id: i64,
        status: String,
        local_date: String,
        check_type: String,
    }

    let existing = sqlx::query_as::<_, RowInfo>(
        "SELECT user_id, status, local_date, check_type FROM attendances WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("Data absensi tidak ditemukan"))?;

    if existing.status == new_status {
        return Err(AppError::conflict(format!(
            "Absensi sudah berstatus {new_status}"
        )));
    }

    let now = Utc::now().to_rfc3339();
    sqlx::query("UPDATE attendances SET status = ?, approved_by = ?, approved_at = ? WHERE id = ?")
        .bind(new_status)
        .bind(auth.id)
        .bind(&now)
        .bind(id)
        .execute(&state.db)
        .await?;

    let action = if new_status == "approved" {
        "APPROVE_REMOTE_ATTENDANCE"
    } else {
        "REJECT_REMOTE_ATTENDANCE"
    };
    record_audit(
        &state.db,
        auth.id,
        action,
        "attendance",
        id,
        Some(json!({ "note": note })),
    )
    .await;

    let label = if new_status == "approved" { "disetujui" } else { "ditolak" };
    notify_user(
        &state,
        existing.user_id,
        &format!("Absen Jarak Jauh {}", if new_status == "approved" { "Disetujui" } else { "Ditolak" }),
        &format!(
            "Absen check-{} tanggal {} telah {}.",
            existing.check_type, existing.local_date, label
        ),
        "approval",
    )
    .await;

    state.emit_event(
        "approval_updated",
        Some(existing.user_id),
        Some("hr"),
        json!({ "entity": "attendance", "id": id, "status": new_status }),
    );

    Ok(Json(json!({
        "id": id,
        "status": new_status,
        "approved_at": now
    })))
}
