use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::routes::auth::{fetch_user_profile, UserProfileRow};
use crate::seed::hash_password;
use crate::services::audit::record_audit;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::Datelike;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct ListUsersQuery {
    pub search: Option<String>,
    pub department_id: Option<i64>,
    pub status: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    pub employee_code: String,
    pub phone: Option<String>,
    pub role: String,
    pub department_id: Option<i64>,
    pub office_id: Option<i64>,
    pub shift_id: Option<i64>,
}

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub phone: Option<String>,
    pub status: Option<String>,
    pub role: Option<String>,
    pub department_id: Option<i64>,
    pub office_id: Option<i64>,
    pub shift_id: Option<i64>,
    pub password: Option<String>,
}

pub async fn list_users(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<ListUsersQuery>,
) -> AppResult<Json<Vec<UserProfileRow>>> {
    auth.require_hr_or_admin()?;

    let mut sql = String::from(
        "SELECT u.id, u.name, u.email, u.employee_code, u.phone, u.avatar_url, u.join_date, u.status,
                r.name AS role,
                u.department_id, d.name AS department_name,
                u.office_id, o.name AS office_name, o.latitude AS office_latitude,
                o.longitude AS office_longitude, o.radius_meters AS office_radius_meters,
                u.shift_id, s.name AS shift_name, s.start_time AS shift_start_time,
                s.end_time AS shift_end_time, s.grace_minutes AS shift_grace_minutes,
                s.timezone AS shift_timezone,
                (u.face_embedding IS NOT NULL AND u.face_embedding != '') AS face_enrolled
         FROM users u
         JOIN roles r ON u.role_id = r.id
         LEFT JOIN departments d ON u.department_id = d.id
         LEFT JOIN offices o ON u.office_id = o.id
         LEFT JOIN shifts s ON u.shift_id = s.id
         WHERE 1=1",
    );

    if q.department_id.is_some() {
        sql.push_str(" AND u.department_id = ?");
    }
    if q.status.is_some() {
        sql.push_str(" AND u.status = ?");
    }
    if q.search.as_deref().is_some_and(|s| !s.trim().is_empty()) {
        sql.push_str(" AND (LOWER(u.name) LIKE ? OR LOWER(u.email) LIKE ? OR LOWER(u.employee_code) LIKE ?)");
    }
    sql.push_str(" ORDER BY u.id ASC");

    let mut query = sqlx::query_as::<_, UserProfileRow>(&sql);
    if let Some(dept_id) = q.department_id {
        query = query.bind(dept_id);
    }
    if let Some(status) = q.status {
        query = query.bind(status);
    }
    if let Some(search) = q.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pat = format!("%{}%", search.to_lowercase());
        query = query.bind(pat.clone()).bind(pat.clone()).bind(pat);
    }

    let users = query.fetch_all(&state.db).await?;
    Ok(Json(users))
}

pub async fn get_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<UserProfileRow>> {
    if auth.id != id {
        auth.require_hr_or_admin()?;
    }
    Ok(Json(fetch_user_profile(&state.db, id).await?))
}

pub async fn create_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateUserRequest>,
) -> AppResult<Json<UserProfileRow>> {
    auth.require_hr_or_admin()?;

    let name = req.name.trim();
    let email = req.email.trim().to_lowercase();
    let code = req.employee_code.trim();
    if name.is_empty() || email.is_empty() || code.is_empty() || req.password.len() < 8 {
        return Err(AppError::bad_request(
            "Nama, email, kode karyawan wajib diisi dan password minimal 8 karakter",
        ));
    }

    let role_name = req.role.trim().to_lowercase();
    if role_name == "admin" && !auth.is_admin() {
        return Err(AppError::forbidden("Hanya Admin yang dapat membuat akun Admin"));
    }

    let role_id: i64 = sqlx::query_scalar("SELECT id FROM roles WHERE name = ?")
        .bind(&role_name)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::bad_request("Role tidak valid (admin, hr, employee)"))?;

    let password_hash = hash_password(&req.password).map_err(AppError::internal)?;

    let res = sqlx::query(
        "INSERT INTO users (name, email, password_hash, employee_code, phone, role_id, department_id, office_id, shift_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(name)
    .bind(&email)
    .bind(&password_hash)
    .bind(code)
    .bind(req.phone.as_deref())
    .bind(role_id)
    .bind(req.department_id)
    .bind(req.office_id)
    .bind(req.shift_id)
    .execute(&state.db)
    .await?;

    let new_uid = res.last_insert_rowid();

    // Provision default annual leave quotas for current year
    let year = chrono::Utc::now().year();
    let leave_types: Vec<(i64, f64)> =
        sqlx::query_as("SELECT id, default_annual_quota FROM leave_types")
            .fetch_all(&state.db)
            .await?;
    for (lt_id, quota) in leave_types {
        sqlx::query(
            "INSERT OR IGNORE INTO leave_quotas (user_id, leave_type_id, year, quota_days, used_days)
             VALUES (?, ?, ?, ?, 0.0)",
        )
        .bind(new_uid)
        .bind(lt_id)
        .bind(year)
        .bind(quota)
        .execute(&state.db)
        .await?;
    }

    record_audit(
        &state.db,
        auth.id,
        "CREATE_USER",
        "user",
        new_uid,
        Some(json!({ "email": email, "role": role_name })),
    )
    .await;

    Ok(Json(fetch_user_profile(&state.db, new_uid).await?))
}

pub async fn update_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<UpdateUserRequest>,
) -> AppResult<Json<UserProfileRow>> {
    auth.require_hr_or_admin()?;

    let existing = fetch_user_profile(&state.db, id).await?;

    let role_id = if let Some(role_str) = req.role.as_deref() {
        let r = role_str.trim().to_lowercase();
        if r == "admin" && !auth.is_admin() {
            return Err(AppError::forbidden("Hanya Admin yang dapat menetapkan role Admin"));
        }
        sqlx::query_scalar::<_, i64>("SELECT id FROM roles WHERE name = ?")
            .bind(&r)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::bad_request("Role tidak valid"))?
    } else {
        sqlx::query_scalar::<_, i64>("SELECT role_id FROM users WHERE id = ?")
            .bind(id)
            .fetch_one(&state.db)
            .await?
    };

    let status = req.status.unwrap_or(existing.status);
    if status != "active" && status != "inactive" {
        return Err(AppError::bad_request("Status harus active atau inactive"));
    }

    if let Some(new_pw) = req.password.as_deref().filter(|p| !p.is_empty()) {
        if new_pw.len() < 8 {
            return Err(AppError::bad_request("Password baru minimal 8 karakter"));
        }
        let pw_hash = hash_password(new_pw).map_err(AppError::internal)?;
        sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
            .bind(&pw_hash)
            .bind(id)
            .execute(&state.db)
            .await?;
    }

    sqlx::query(
        "UPDATE users
         SET name = ?, phone = ?, status = ?, role_id = ?, department_id = ?, office_id = ?, shift_id = ?
         WHERE id = ?",
    )
    .bind(req.name.unwrap_or(existing.name))
    .bind(req.phone.or(existing.phone))
    .bind(&status)
    .bind(role_id)
    .bind(req.department_id.or(existing.department_id))
    .bind(req.office_id.or(existing.office_id))
    .bind(req.shift_id.or(existing.shift_id))
    .bind(id)
    .execute(&state.db)
    .await?;

    record_audit(
        &state.db,
        auth.id,
        "UPDATE_USER",
        "user",
        id,
        Some(json!({ "status": status })),
    )
    .await;

    Ok(Json(fetch_user_profile(&state.db, id).await?))
}

pub async fn deactivate_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_hr_or_admin()?;
    if auth.id == id {
        return Err(AppError::bad_request("Tidak dapat menonaktifkan akun sendiri"));
    }

    let res = sqlx::query("UPDATE users SET status = 'inactive' WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Pengguna tidak ditemukan"));
    }

    sqlx::query("DELETE FROM refresh_tokens WHERE user_id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;

    record_audit(&state.db, auth.id, "DEACTIVATE_USER", "user", id, None).await;
    Ok(Json(json!({ "message": "Akun karyawan dinonaktifkan" })))
}
