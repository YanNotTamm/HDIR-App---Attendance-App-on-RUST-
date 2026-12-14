use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct AuditQuery {
    pub action: Option<String>,
    pub entity: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AuditLogRow {
    pub id: i64,
    pub actor_id: i64,
    pub actor_name: Option<String>,
    pub action: String,
    pub entity: String,
    pub entity_id: i64,
    pub meta: Option<String>,
    pub created_at: String,
}

pub async fn list_audit_logs(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<AuditQuery>,
) -> AppResult<Json<Vec<AuditLogRow>>> {
    auth.require_hr_or_admin()?;
    let limit = q.limit.unwrap_or(100).clamp(1, 500);

    let mut sql = String::from(
        "SELECT al.id, al.actor_id, u.name AS actor_name, al.action, al.entity,
                al.entity_id, al.meta, al.created_at
         FROM audit_logs al
         LEFT JOIN users u ON al.actor_id = u.id
         WHERE 1=1",
    );
    if q.action.is_some() {
        sql.push_str(" AND al.action = ?");
    }
    if q.entity.is_some() {
        sql.push_str(" AND al.entity = ?");
    }
    sql.push_str(" ORDER BY al.id DESC LIMIT ?");

    let mut query = sqlx::query_as::<_, AuditLogRow>(&sql);
    if let Some(act) = q.action {
        query = query.bind(act);
    }
    if let Some(ent) = q.entity {
        query = query.bind(ent);
    }
    query = query.bind(limit);

    let rows = query.fetch_all(&state.db).await?;
    Ok(Json(rows))
}
