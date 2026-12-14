use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::audit::record_audit;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, sqlx::FromRow)]
pub struct DepartmentRow {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct DepartmentPayload {
    pub name: String,
    pub description: Option<String>,
}

pub async fn list_departments(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<Vec<DepartmentRow>>> {
    let rows = sqlx::query_as::<_, DepartmentRow>(
        "SELECT id, name, description, created_at FROM departments ORDER BY name ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn create_department(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<DepartmentPayload>,
) -> AppResult<Json<DepartmentRow>> {
    auth.require_hr_or_admin()?;
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Nama departemen wajib diisi"));
    }

    let res = sqlx::query("INSERT INTO departments (name, description) VALUES (?, ?)")
        .bind(name)
        .bind(req.description.as_deref())
        .execute(&state.db)
        .await?;
    let id = res.last_insert_rowid();

    record_audit(&state.db, auth.id, "CREATE_DEPARTMENT", "department", id, None).await;

    let row = sqlx::query_as::<_, DepartmentRow>(
        "SELECT id, name, description, created_at FROM departments WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn update_department(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<DepartmentPayload>,
) -> AppResult<Json<DepartmentRow>> {
    auth.require_hr_or_admin()?;
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Nama departemen wajib diisi"));
    }

    let res = sqlx::query("UPDATE departments SET name = ?, description = ? WHERE id = ?")
        .bind(name)
        .bind(req.description.as_deref())
        .bind(id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Departemen tidak ditemukan"));
    }

    record_audit(&state.db, auth.id, "UPDATE_DEPARTMENT", "department", id, None).await;
    let row = sqlx::query_as::<_, DepartmentRow>(
        "SELECT id, name, description, created_at FROM departments WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(row))
}

pub async fn delete_department(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_hr_or_admin()?;
    let res = sqlx::query("DELETE FROM departments WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Departemen tidak ditemukan"));
    }
    record_audit(&state.db, auth.id, "DELETE_DEPARTMENT", "department", id, None).await;
    Ok(Json(json!({ "message": "Departemen dihapus" })))
}
