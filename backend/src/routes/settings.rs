use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::state::AppState;
use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, sqlx::FromRow)]
pub struct SettingRow {
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

#[derive(Deserialize)]
pub struct UpdateSettingsRequest {
    pub settings: HashMap<String, String>,
}

const ALLOWED_KEYS: [&str; 4] = [
    "enforce_device_binding",
    "face_match_threshold",
    "require_liveness",
    "require_face_on_checkin",
];

pub async fn get_settings(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<SettingRow>>> {
    auth.require_hr_or_admin()?;
    let rows = sqlx::query_as::<_, SettingRow>(
        "SELECT key, value, updated_at FROM app_settings ORDER BY key ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn update_settings(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<UpdateSettingsRequest>,
) -> AppResult<Json<Vec<SettingRow>>> {
    auth.require_admin()?;

    for (key, val) in &req.settings {
        if !ALLOWED_KEYS.contains(&key.as_str()) {
            return Err(AppError::bad_request(format!("Kunci pengaturan tidak dikenal: {key}")));
        }
        if key == "face_match_threshold" {
            let parsed = val
                .parse::<f64>()
                .map_err(|_| AppError::bad_request("face_match_threshold harus angka desimal"))?;
            if !(0.1..=1.5).contains(&parsed) {
                return Err(AppError::bad_request("face_match_threshold harus antara 0.1 - 1.5"));
            }
        } else if val != "true" && val != "false" {
            return Err(AppError::bad_request(format!("{key} harus 'true' atau 'false'")));
        }

        sqlx::query(
            "INSERT INTO app_settings (key, value, updated_at)
             VALUES (?, ?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        )
        .bind(key)
        .bind(val)
        .execute(&state.db)
        .await?;
    }

    record_audit(
        &state.db,
        auth.id,
        "UPDATE_SETTINGS",
        "app_settings",
        0,
        Some(serde_json::json!(req.settings)),
    )
    .await;

    let rows = sqlx::query_as::<_, SettingRow>(
        "SELECT key, value, updated_at FROM app_settings ORDER BY key ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}
