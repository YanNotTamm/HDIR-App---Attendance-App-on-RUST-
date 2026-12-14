use crate::error::{AppError, AppResult};
use crate::middleware::auth::{create_access_token, AuthUser};
use crate::seed::hash_password;
use crate::services::audit::record_audit;
use crate::state::AppState;
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::extract::State;
use axum::Json;
use chrono::{Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct UserProfileRow {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub employee_code: String,
    pub phone: Option<String>,
    pub avatar_url: Option<String>,
    pub join_date: String,
    pub status: String,
    pub role: String,
    pub department_id: Option<i64>,
    pub department_name: Option<String>,
    pub office_id: Option<i64>,
    pub office_name: Option<String>,
    pub office_latitude: Option<f64>,
    pub office_longitude: Option<f64>,
    pub office_radius_meters: Option<i64>,
    pub shift_id: Option<i64>,
    pub shift_name: Option<String>,
    pub shift_start_time: Option<String>,
    pub shift_end_time: Option<String>,
    pub shift_grace_minutes: Option<i64>,
    pub shift_timezone: Option<String>,
    pub face_enrolled: bool,
}

pub async fn fetch_user_profile(db: &sqlx::SqlitePool, user_id: i64) -> AppResult<UserProfileRow> {
    let profile = sqlx::query_as::<_, UserProfileRow>(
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
         WHERE u.id = ?",
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan"))?;

    Ok(profile)
}

fn generate_refresh_token() -> (String, String) {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let raw = hex::encode(bytes);
    let hash = hash_token(&raw);
    (raw, hash)
}

fn hash_token(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let email = req.email.trim().to_lowercase();
    if email.is_empty() || req.password.is_empty() {
        return Err(AppError::bad_request("Email dan password wajib diisi"));
    }

    #[derive(sqlx::FromRow)]
    struct AuthRow {
        id: i64,
        email: String,
        password_hash: String,
        status: String,
        role: String,
    }

    let user = sqlx::query_as::<_, AuthRow>(
        "SELECT u.id, u.email, u.password_hash, u.status, r.name AS role
         FROM users u
         JOIN roles r ON u.role_id = r.id
         WHERE LOWER(u.email) = ?",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::unauthorized("Email atau password salah"))?;

    if user.status != "active" {
        return Err(AppError::forbidden("Akun karyawan sedang nonaktif"));
    }

    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|_| AppError::internal("Format hash password tidak valid"))?;
    Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::unauthorized("Email atau password salah"))?;

    let access_token = create_access_token(
        user.id,
        &user.email,
        &user.role,
        &state.config.jwt_secret,
        state.config.jwt_expiry_secs,
    )?;

    let (raw_refresh, token_hash) = generate_refresh_token();
    let expires_at = (Utc::now() + Duration::days(state.config.refresh_expiry_days)).to_rfc3339();

    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES (?, ?, ?)",
    )
    .bind(user.id)
    .bind(&token_hash)
    .bind(&expires_at)
    .execute(&state.db)
    .await?;

    record_audit(&state.db, user.id, "LOGIN", "user", user.id, None).await;
    let profile = fetch_user_profile(&state.db, user.id).await?;

    Ok(Json(json!({
        "access_token": access_token,
        "refresh_token": raw_refresh,
        "token_type": "Bearer",
        "expires_in": state.config.jwt_expiry_secs,
        "user": profile
    })))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if req.refresh_token.trim().is_empty() {
        return Err(AppError::bad_request("Refresh token wajib diisi"));
    }

    let token_hash = hash_token(req.refresh_token.trim());

    #[derive(sqlx::FromRow)]
    struct TokenRow {
        id: i64,
        user_id: i64,
        expires_at: String,
        revoked: i64,
        email: String,
        role: String,
        status: String,
    }

    let row = sqlx::query_as::<_, TokenRow>(
        "SELECT rt.id, rt.user_id, rt.expires_at, rt.revoked, u.email, r.name AS role, u.status
         FROM refresh_tokens rt
         JOIN users u ON rt.user_id = u.id
         JOIN roles r ON u.role_id = r.id
         WHERE rt.token_hash = ?",
    )
    .bind(&token_hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::unauthorized("Refresh token tidak valid"))?;

    // Delete old token immediately (rotation)
    sqlx::query("DELETE FROM refresh_tokens WHERE id = ?")
        .bind(row.id)
        .execute(&state.db)
        .await?;

    if row.revoked != 0 || row.status != "active" {
        return Err(AppError::unauthorized("Refresh token tidak berlaku"));
    }

    let exp_dt = chrono::DateTime::parse_from_rfc3339(&row.expires_at)
        .map_err(|_| AppError::unauthorized("Token kedaluwarsa"))?;
    if exp_dt.with_timezone(&Utc) < Utc::now() {
        return Err(AppError::unauthorized("Refresh token sudah kedaluwarsa"));
    }

    let access_token = create_access_token(
        row.user_id,
        &row.email,
        &row.role,
        &state.config.jwt_secret,
        state.config.jwt_expiry_secs,
    )?;

    let (new_raw, new_hash) = generate_refresh_token();
    let new_expires = (Utc::now() + Duration::days(state.config.refresh_expiry_days)).to_rfc3339();
    sqlx::query("INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES (?, ?, ?)")
        .bind(row.user_id)
        .bind(&new_hash)
        .bind(&new_expires)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({
        "access_token": access_token,
        "refresh_token": new_raw,
        "token_type": "Bearer",
        "expires_in": state.config.jwt_expiry_secs
    })))
}

pub async fn logout(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<RefreshRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let token_hash = hash_token(req.refresh_token.trim());
    sqlx::query("DELETE FROM refresh_tokens WHERE token_hash = ? AND user_id = ?")
        .bind(&token_hash)
        .bind(auth.id)
        .execute(&state.db)
        .await?;

    record_audit(&state.db, auth.id, "LOGOUT", "user", auth.id, None).await;
    Ok(Json(json!({ "message": "Logout berhasil" })))
}

pub async fn me(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<UserProfileRow>> {
    let profile = fetch_user_profile(&state.db, auth.id).await?;
    Ok(Json(profile))
}

pub async fn change_password(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<ChangePasswordRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if req.new_password.len() < 8 {
        return Err(AppError::bad_request("Password baru minimal 8 karakter"));
    }

    let current_hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?")
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;

    let parsed = PasswordHash::new(&current_hash)
        .map_err(|_| AppError::internal("Hash password rusak"))?;
    Argon2::default()
        .verify_password(req.current_password.as_bytes(), &parsed)
        .map_err(|_| AppError::bad_request("Password saat ini salah"))?;

    let new_hash = hash_password(&req.new_password).map_err(AppError::internal)?;
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(&new_hash)
        .bind(auth.id)
        .execute(&state.db)
        .await?;

    record_audit(&state.db, auth.id, "CHANGE_PASSWORD", "user", auth.id, None).await;
    Ok(Json(json!({ "message": "Password berhasil diubah" })))
}
