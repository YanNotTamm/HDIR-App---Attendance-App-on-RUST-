use sqlx::SqlitePool;

pub async fn record_audit(
    pool: &SqlitePool,
    actor_id: i64,
    action: &str,
    entity: &str,
    entity_id: i64,
    meta: Option<serde_json::Value>,
) {
    let meta_str = meta.map(|v| v.to_string());
    if let Err(e) = sqlx::query(
        "INSERT INTO audit_logs (actor_id, action, entity, entity_id, meta) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(actor_id)
    .bind(action)
    .bind(entity)
    .bind(entity_id)
    .bind(meta_str)
    .execute(pool)
    .await
    {
        tracing::warn!("Best-effort audit log failed: {}", e);
    }
}
