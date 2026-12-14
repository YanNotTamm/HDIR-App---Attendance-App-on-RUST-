pub mod attendance;
pub mod audit;
pub mod auth;
pub mod corrections;
pub mod departments;
pub mod devices;
pub mod events;
pub mod face;
pub mod files;
pub mod health;
pub mod holidays;
pub mod leaves;
pub mod notifications;
pub mod offices;
pub mod overtime;
pub mod reports;
pub mod settings;
pub mod shifts;
pub mod users;

use crate::middleware::rate_limit::rate_limit_middleware;
use crate::state::AppState;
use axum::extract::DefaultBodyLimit;
use axum::http::Method;
use axum::middleware;
use axum::routing::{delete, get, post, put};
use axum::Router;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub fn build_router(state: AppState) -> Router {
    let cors = if state.config.cors_origin == "*" {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE, Method::OPTIONS])
            .allow_headers(Any)
    } else {
        let origins: Vec<_> = state
            .config
            .cors_origin
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE, Method::OPTIONS])
            .allow_headers(Any)
    };

    let api = Router::new()
        .route("/health", get(health::health_check))
        // Auth
        .route("/auth/login", post(auth::login))
        .route("/auth/refresh", post(auth::refresh))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/change-password", post(auth::change_password))
        // Users
        .route("/users", get(users::list_users).post(users::create_user))
        .route(
            "/users/{id}",
            get(users::get_user)
                .put(users::update_user)
                .delete(users::deactivate_user),
        )
        // Organization
        .route("/departments", get(departments::list_departments).post(departments::create_department))
        .route("/departments/{id}", put(departments::update_department).delete(departments::delete_department))
        .route("/offices", get(offices::list_offices).post(offices::create_office))
        .route("/offices/{id}", put(offices::update_office).delete(offices::delete_office))
        .route("/shifts", get(shifts::list_shifts).post(shifts::create_shift))
        .route("/shifts/{id}", put(shifts::update_shift).delete(shifts::delete_shift))
        .route("/holidays", get(holidays::list_holidays).post(holidays::create_holiday))
        .route("/holidays/{id}", delete(holidays::delete_holiday))
        // Face & Devices
        .route("/face/enroll", post(face::enroll_face))
        .route("/face/verify", post(face::verify_face))
        .route("/face/status", get(face::face_status))
        .route("/devices", get(devices::list_my_devices))
        .route("/devices/bind", post(devices::bind_device))
        .route("/devices/is-bound", get(devices::is_bound))
        .route("/devices/{id}", delete(devices::revoke_device))
        // Attendance & Corrections
        .route("/attendance/check", post(attendance::check_attendance))
        .route("/attendance/today", get(attendance::my_today))
        .route("/attendance/history", get(attendance::history))
        .route("/attendance/pending", get(attendance::pending_remote))
        .route("/attendance/today-summary", get(attendance::today_summary))
        .route("/attendance/{id}/approve", post(attendance::approve_remote))
        .route("/attendance/{id}/reject", post(attendance::reject_remote))
        .route("/corrections", get(corrections::list_corrections).post(corrections::create_correction))
        .route("/corrections/{id}/approve", post(corrections::approve_correction))
        .route("/corrections/{id}/reject", post(corrections::reject_correction))
        // Leaves
        .route("/leave/types", get(leaves::list_leave_types).post(leaves::create_leave_type))
        .route("/leave/quotas", get(leaves::get_quotas))
        .route("/leave/requests", get(leaves::list_leaves).post(leaves::create_leave_request))
        .route("/leave/requests/{id}/approve", post(leaves::approve_leave))
        .route("/leave/requests/{id}/reject", post(leaves::reject_leave))
        // Overtime
        .route("/overtime", get(overtime::list_overtime).post(overtime::create_overtime))
        .route("/overtime/{id}/approve", post(overtime::approve_overtime))
        .route("/overtime/{id}/reject", post(overtime::reject_overtime))
        // Notifications, Reports, Audit, Settings, Files, SSE
        .route("/notifications", get(notifications::list_notifications))
        .route("/notifications/{id}/read", post(notifications::mark_read))
        .route("/notifications/read-all", post(notifications::mark_all_read))
        .route("/notifications/push/subscribe", post(notifications::subscribe_push))
        .route("/reports/attendance", get(reports::attendance_report))
        .route("/reports/attendance/export", get(reports::export_attendance_csv))
        .route("/audit-logs", get(audit::list_audit_logs))
        .route("/settings", get(settings::get_settings).put(settings::update_settings))
        .route("/files/{category}/{filename}", get(files::get_protected_file))
        .route("/events/stream", get(events::stream_events));

    Router::new()
        .nest("/api/v1", api)
        .layer(middleware::from_fn_with_state(state.clone(), rate_limit_middleware))
        .layer(DefaultBodyLimit::max(6 * 1024 * 1024)) // 6 MB for base64 selfie + liveness frame
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
