use crate::error::AppError;
use crate::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: i64,
    pub email: String,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: i64,
    pub email: String,
    pub role: String,
}

impl AuthUser {
    pub fn is_hr_or_admin(&self) -> bool {
        self.role == "admin" || self.role == "hr"
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn require_hr_or_admin(&self) -> Result<(), AppError> {
        if self.is_hr_or_admin() {
            Ok(())
        } else {
            Err(AppError::forbidden("Akses khusus HR atau Admin"))
        }
    }

    pub fn require_admin(&self) -> Result<(), AppError> {
        if self.is_admin() {
            Ok(())
        } else {
            Err(AppError::forbidden("Akses khusus Admin"))
        }
    }
}

pub fn create_access_token(
    user_id: i64,
    email: &str,
    role: &str,
    secret: &str,
    expiry_secs: i64,
) -> Result<String, AppError> {
    let now = chrono::Utc::now().timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        email: email.to_string(),
        role: role.to_string(),
        iat: now,
        exp: now + expiry_secs.max(60) as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::internal(format!("Gagal membuat token JWT: {e}")))
}

pub fn decode_access_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::unauthorized("Token tidak valid atau sudah kedaluwarsa"))
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::unauthorized("Header Authorization tidak ditemukan"))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::unauthorized("Format Authorization harus Bearer <token>"))?;

        let claims = decode_access_token(token, &state.config.jwt_secret)?;

        // Verify user still exists and is active
        let status: Option<String> = sqlx::query_scalar("SELECT status FROM users WHERE id = ?")
            .bind(claims.sub)
            .fetch_optional(&state.db)
            .await?;

        match status.as_deref() {
            Some("active") => Ok(AuthUser {
                id: claims.sub,
                email: claims.email,
                role: claims.role,
            }),
            Some(_) => Err(AppError::forbidden("Akun karyawan sedang nonaktif")),
            None => Err(AppError::unauthorized("Pengguna tidak ditemukan")),
        }
    }
}
