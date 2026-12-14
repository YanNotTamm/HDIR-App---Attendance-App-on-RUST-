use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::IntoResponse;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct ReportQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    pub user_id: Option<i64>,
    pub department_id: Option<i64>,
}

#[derive(Serialize, Clone)]
pub struct DailyAttendanceReportRow {
    pub date: String,
    pub user_id: i64,
    pub employee_code: String,
    pub user_name: String,
    pub department_name: Option<String>,
    pub check_in: Option<String>,
    pub check_out: Option<String>,
    pub mode: String,
    pub status: String,
    pub work_minutes: i64,
    pub late_minutes: i64,
    pub early_leave_minutes: i64,
    pub approved_overtime_minutes: i64,
}

#[derive(sqlx::FromRow)]
struct RawAttendanceRecord {
    user_id: i64,
    employee_code: String,
    user_name: String,
    department_name: Option<String>,
    local_date: String,
    check_type: String,
    timestamp: String,
    mode: String,
    status: String,
    late_minutes: i64,
    early_leave_minutes: i64,
}

#[derive(sqlx::FromRow)]
struct RawOvertime {
    user_id: i64,
    work_date: String,
    duration_minutes: i64,
}

async fn build_report_rows(
    state: &AppState,
    auth: &AuthUser,
    q: &ReportQuery,
) -> AppResult<Vec<DailyAttendanceReportRow>> {
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let default_from = (Utc::now() - chrono::Duration::days(30))
        .format("%Y-%m-%d")
        .to_string();
    let from = q.from.clone().unwrap_or(default_from);
    let to = q.to.clone().unwrap_or(today);

    NaiveDate::parse_from_str(&from, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format from harus YYYY-MM-DD"))?;
    NaiveDate::parse_from_str(&to, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format to harus YYYY-MM-DD"))?;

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
        "SELECT a.user_id, u.employee_code, u.name AS user_name, d.name AS department_name,
                a.local_date, a.check_type, a.timestamp, a.mode, a.status,
                a.late_minutes, a.early_leave_minutes
         FROM attendances a
         JOIN users u ON a.user_id = u.id
         LEFT JOIN departments d ON u.department_id = d.id
         WHERE a.local_date >= ? AND a.local_date <= ? AND a.status != 'rejected'",
    );
    if target_uid.is_some() {
        sql.push_str(" AND a.user_id = ?");
    }
    if q.department_id.is_some() {
        sql.push_str(" AND u.department_id = ?");
    }
    sql.push_str(" ORDER BY a.local_date DESC, a.user_id ASC, a.id ASC");

    let mut query = sqlx::query_as::<_, RawAttendanceRecord>(&sql)
        .bind(&from)
        .bind(&to);
    if let Some(uid) = target_uid {
        query = query.bind(uid);
    }
    if let Some(dept_id) = q.department_id {
        query = query.bind(dept_id);
    }
    let records = query.fetch_all(&state.db).await?;

    let ot_rows = sqlx::query_as::<_, RawOvertime>(
        "SELECT user_id, work_date, duration_minutes
         FROM overtime_requests
         WHERE status = 'approved' AND work_date >= ? AND work_date <= ?",
    )
    .bind(&from)
    .bind(&to)
    .fetch_all(&state.db)
    .await?;

    let mut ot_map: BTreeMap<(i64, String), i64> = BTreeMap::new();
    for ot in ot_rows {
        *ot_map.entry((ot.user_id, ot.work_date)).or_insert(0) += ot.duration_minutes;
    }

    let mut grouped: BTreeMap<(String, i64), DailyAttendanceReportRow> = BTreeMap::new();
    for rec in records {
        let key = (rec.local_date.clone(), rec.user_id);
        let ot_mins = *ot_map.get(&(rec.user_id, rec.local_date.clone())).unwrap_or(&0);
        let entry = grouped.entry(key).or_insert_with(|| DailyAttendanceReportRow {
            date: rec.local_date.clone(),
            user_id: rec.user_id,
            employee_code: rec.employee_code.clone(),
            user_name: rec.user_name.clone(),
            department_name: rec.department_name.clone(),
            check_in: None,
            check_out: None,
            mode: rec.mode.clone(),
            status: rec.status.clone(),
            work_minutes: 0,
            late_minutes: 0,
            early_leave_minutes: 0,
            approved_overtime_minutes: ot_mins,
        });

        if rec.check_type == "in" {
            entry.check_in = Some(rec.timestamp.clone());
            entry.late_minutes = rec.late_minutes;
            entry.mode = rec.mode;
            entry.status = rec.status;
        } else if rec.check_type == "out" {
            entry.check_out = Some(rec.timestamp.clone());
            entry.early_leave_minutes = rec.early_leave_minutes;
        }
    }

    for row in grouped.values_mut() {
        if let (Some(cin), Some(cout)) = (&row.check_in, &row.check_out) {
            if let (Ok(t1), Ok(t2)) = (DateTime::parse_from_rfc3339(cin), DateTime::parse_from_rfc3339(cout)) {
                let mins = t2.signed_duration_since(t1).num_minutes();
                row.work_minutes = mins.max(0);
            }
        }
    }

    Ok(grouped.into_values().rev().collect())
}

pub async fn attendance_report(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<ReportQuery>,
) -> AppResult<Json<Vec<DailyAttendanceReportRow>>> {
    let rows = build_report_rows(&state, &auth, &q).await?;
    Ok(Json(rows))
}

pub async fn export_attendance_csv(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<ReportQuery>,
) -> AppResult<impl IntoResponse> {
    let rows = build_report_rows(&state, &auth, &q).await?;

    let mut wtr = csv::Writer::from_writer(Vec::new());
    wtr.write_record([
        "Tanggal",
        "Kode Karyawan",
        "Nama",
        "Departemen",
        "Check In",
        "Check Out",
        "Mode",
        "Status",
        "Menit Kerja",
        "Telat (Menit)",
        "Pulang Cepat (Menit)",
        "Lembur Disetujui (Menit)",
    ])
    .map_err(|e| AppError::internal(format!("CSV error: {e}")))?;

    for r in rows {
        wtr.write_record([
            r.date,
            r.employee_code,
            r.user_name,
            r.department_name.unwrap_or_default(),
            r.check_in.unwrap_or_default(),
            r.check_out.unwrap_or_default(),
            r.mode,
            r.status,
            r.work_minutes.to_string(),
            r.late_minutes.to_string(),
            r.early_leave_minutes.to_string(),
            r.approved_overtime_minutes.to_string(),
        ])
        .map_err(|e| AppError::internal(format!("CSV error: {e}")))?;
    }

    let data = wtr
        .into_inner()
        .map_err(|e| AppError::internal(format!("CSV flush error: {e}")))?;

    // Prefix UTF-8 BOM for clean Excel compatibility on Windows
    let mut out = vec![0xEF, 0xBB, 0xBF];
    out.extend_from_slice(&data);

    Ok((
        [
            (CONTENT_TYPE, "text/csv; charset=utf-8"),
            (CONTENT_DISPOSITION, "attachment; filename=\"laporan-absensi.csv\""),
        ],
        out,
    ))
}
