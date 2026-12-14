use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::services::face::{decode_base64_image, euclidean_distance, extract_descriptor};
use crate::state::AppState;
use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct FacePhotoRequest {
    pub photo_base64: String,
    pub user_id: Option<i64>,
}

pub async fn get_face_threshold(db: &sqlx::SqlitePool) -> f64 {
    sqlx::query_scalar::<_, String>("SELECT value FROM app_settings WHERE key = 'face_match_threshold'")
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.45)
}

pub async fn enroll_face(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<FacePhotoRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let target_uid = match req.user_id {
        Some(uid) if uid != auth.id => {
            auth.require_hr_or_admin()?;
            uid
        }
        _ => auth.id,
    };

    let decoded = decode_base64_image(&req.photo_base64)?;
    let descriptor = extract_descriptor(&decoded.image);
    let json_desc = serde_json::to_string(&descriptor)
        .map_err(|e| AppError::internal(format!("Gagal serialisasi deskriptor: {e}")))?;

    let res = sqlx::query("UPDATE users SET face_embedding = ? WHERE id = ?")
        .bind(&json_desc)
        .bind(target_uid)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Pengguna tidak ditemukan"));
    }

    record_audit(
        &state.db,
        auth.id,
        "ENROLL_FACE",
        "user",
        target_uid,
        Some(json!({ "descriptor_dims": descriptor.len() })),
    )
    .await;

    Ok(Json(json!({
        "enrolled": true,
        "user_id": target_uid,
        "descriptor_dims": descriptor.len(),
        "message": "Wajah berhasil didaftarkan"
    })))
}

pub async fn verify_face(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<FacePhotoRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let stored_opt: Option<String> =
        sqlx::query_scalar("SELECT face_embedding FROM users WHERE id = ?")
            .bind(auth.id)
            .fetch_optional(&state.db)
            .await?
            .flatten();

    let stored_json = stored_opt
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| AppError::bad_request("Wajah belum didaftarkan. Silakan daftarkan wajah di Profil."))?;

    let stored_desc: Vec<f64> = serde_json::from_str(&stored_json)
        .map_err(|_| AppError::internal("Data wajah tersimpan rusak"))?;

    let decoded = decode_base64_image(&req.photo_base64)?;
    let live_desc = extract_descriptor(&decoded.image);
    let distance = euclidean_distance(&stored_desc, &live_desc)?;
    let threshold = get_face_threshold(&state.db).await;
    let matched = distance <= threshold;

    Ok(Json(json!({
        "matched": matched,
        "distance": distance,
        "threshold": threshold
    })))
}

pub async fn face_status(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let has_face: bool = sqlx::query_scalar(
        "SELECT (face_embedding IS NOT NULL AND face_embedding != '') FROM users WHERE id = ?",
    )
    .bind(auth.id)
    .fetch_one(&state.db)
    .await?;

    let threshold = get_face_threshold(&state.db).await;
    Ok(Json(json!({
        "enrolled": has_face,
        "threshold": threshold
    })))
}
