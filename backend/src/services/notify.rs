use crate::state::AppState;
use serde_json::json;

pub async fn notify_user(
    state: &AppState,
    user_id: i64,
    title: &str,
    body: &str,
    notif_type: &str,
) {
    let res = sqlx::query(
        "INSERT INTO notifications (user_id, title, body, type) VALUES (?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(title)
    .bind(body)
    .bind(notif_type)
    .execute(&state.db)
    .await;

    if let Ok(r) = res {
        state.emit_event(
            "notification",
            Some(user_id),
            None,
            json!({
                "id": r.last_insert_rowid(),
                "user_id": user_id,
                "title": title,
                "body": body,
                "type": notif_type
            }),
        );
    }
}

pub async fn notify_hr_and_admins(
    state: &AppState,
    title: &str,
    body: &str,
    notif_type: &str,
) {
    let ids: Vec<i64> = sqlx::query_scalar(
        "SELECT u.id FROM users u
         JOIN roles r ON u.role_id = r.id
         WHERE r.name IN ('admin', 'hr') AND u.status = 'active'",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    for uid in ids {
        notify_user(state, uid, title, body, notif_type).await;
    }
}
