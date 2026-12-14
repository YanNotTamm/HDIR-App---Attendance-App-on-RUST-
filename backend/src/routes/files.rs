use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::storage::resolve_safe_path;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;

pub async fn get_protected_file(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((category, filename)): Path<(String, String)>,
) -> AppResult<impl IntoResponse> {
    let path = resolve_safe_path(&state.config.upload_dir, &category, &filename)?;
    let rel_key = format!("{category}/{filename}");

    if !auth.is_hr_or_admin() {
        let owns_file: Option<i64> = if category == "selfies" {
            sqlx::query_scalar("SELECT id FROM attendances WHERE photo_url = ? AND user_id = ?")
                .bind(&rel_key)
                .bind(auth.id)
                .fetch_optional(&state.db)
                .await?
        } else {
            sqlx::query_scalar("SELECT id FROM leave_requests WHERE attachment_url = ? AND user_id = ?")
                .bind(&rel_key)
                .bind(auth.id)
                .fetch_optional(&state.db)
                .await?
        };
        if owns_file.is_none() {
            return Err(AppError::forbidden("Anda tidak berhak mengakses file ini"));
        }
    }

    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| AppError::not_found("File tidak ditemukan"))?;

    let mime = if filename.ends_with(".png") {
        "image/png"
    } else if filename.ends_with(".webp") {
        "image/webp"
    } else {
        "image/jpeg"
    };

    Ok(([(CONTENT_TYPE, mime)], bytes))
}
