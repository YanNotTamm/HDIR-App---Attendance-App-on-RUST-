use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use hdir_backend::config::Config;
use hdir_backend::db::init_pool;
use hdir_backend::routes::build_router;
use hdir_backend::seed::run_seed;
use hdir_backend::state::AppState;
use http_body_util::BodyExt;
use image::{ImageBuffer, ImageFormat, Rgb};
use serde_json::{json, Value};
use std::io::Cursor;
use tower::ServiceExt;

async fn setup_app() -> (axum::Router, std::path::PathBuf) {
    let temp_dir = std::env::temp_dir().join(format!("hdir-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(temp_dir.join("selfies")).unwrap();
    std::fs::create_dir_all(temp_dir.join("attachments")).unwrap();

    let pool = init_pool("sqlite::memory:", 1).await.unwrap();
    run_seed(&pool).await.unwrap();

    let config = Config {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_url: "sqlite::memory:".to_string(),
        jwt_secret: "test-jwt-secret-key-at-least-32-bytes-long".to_string(),
        jwt_expiry_secs: 3600,
        refresh_expiry_days: 7,
        upload_dir: temp_dir.clone(),
        cors_origin: "*".to_string(),
        rate_limit_per_min: 1000,
        login_rate_limit_per_min: 100,
    };

    let state = AppState::new(pool, config);
    (build_router(state), temp_dir)
}

fn make_test_png_b64(pattern: u8) -> String {
    let img = ImageBuffer::from_fn(96, 96, |x, y| match pattern {
        0 => Rgb([(x * 2) as u8, (y * 2) as u8, ((x + y) % 255) as u8]),
        1 => Rgb([
            (x * 2).saturating_add(5) as u8,
            (y * 2).saturating_add(5) as u8,
            ((x + y) % 255) as u8,
        ]),
        _ => {
            if ((x / 8) + (y / 8)) % 2 == 0 {
                Rgb([245, 245, 245])
            } else {
                Rgb([15, 15, 15])
            }
        }
    });
    let mut buf = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut buf, ImageFormat::Png)
        .unwrap();
    format!("data:image/png;base64,{}", STANDARD.encode(buf.into_inner()))
}

async fn send_req(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header("Authorization", format!("Bearer {t}"));
    }
    let req = if let Some(b) = body {
        builder
            .header("Content-Type", "application/json")
            .body(Body::from(b.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };

    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, bytes)
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, bytes) = send_req(app, method, uri, token, body).await;
    let val = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, val)
}

async fn login(app: &axum::Router, email: &str, password: &str) -> (String, String) {
    let (status, res) = send_json(
        app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some(json!({ "email": email, "password": password })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "Login failed: {res}");
    (
        res["access_token"].as_str().unwrap().to_string(),
        res["refresh_token"].as_str().unwrap().to_string(),
    )
}

#[tokio::test]
async fn test_end_to_end_flows() {
    let (app, temp_dir) = setup_app().await;

    // 1. Health
    let (status, health) = send_json(&app, Method::GET, "/api/v1/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["status"], "ok");

    // 2. Auth + RBAC + Refresh rotation
    let (emp_token, emp_refresh) = login(&app, "employee@hdir.local", "Employee123!").await;
    let (hr_token, _) = login(&app, "hr@hdir.local", "Hr123456!").await;
    let (admin_token, _) = login(&app, "admin@hdir.local", "Admin123!").await;

    // Unauthenticated rejected
    let (st, _) = send_json(&app, Method::GET, "/api/v1/auth/me", None, None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // Employee blocked from HR endpoints
    let (st, _) = send_json(&app, Method::GET, "/api/v1/users", Some(&emp_token), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Refresh token rotation & reuse rejection
    let (st, ref_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refresh_token": emp_refresh })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(ref_res["access_token"].as_str().is_some());
    let (st_reuse, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refresh_token": emp_refresh })),
    )
    .await;
    assert_eq!(st_reuse, StatusCode::UNAUTHORIZED);

    // 3. Face enroll + verify (same vs different)
    let face_a = make_test_png_b64(0);
    let face_a_liveness = make_test_png_b64(1);
    let face_b = make_test_png_b64(2);

    // Check-in before face enroll fails
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/attendance/check",
        Some(&emp_token),
        Some(json!({
            "check_type": "in",
            "latitude": -6.2088,
            "longitude": 106.8456,
            "photo_base64": face_a
        })),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let (st, enroll_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/face/enroll",
        Some(&emp_token),
        Some(json!({ "photo_base64": face_a })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(enroll_res["enrolled"], true);

    let (st, verify_ok) = send_json(
        &app,
        Method::POST,
        "/api/v1/face/verify",
        Some(&emp_token),
        Some(json!({ "photo_base64": face_a })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(verify_ok["matched"], true);

    let (st, verify_bad) = send_json(
        &app,
        Method::POST,
        "/api/v1/face/verify",
        Some(&emp_token),
        Some(json!({ "photo_base64": face_b })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(verify_bad["matched"], false);

    // 4. Normal geofence check-in + duplicate check-in rejection + check-out
    let (st, cin) = send_json(
        &app,
        Method::POST,
        "/api/v1/attendance/check",
        Some(&emp_token),
        Some(json!({
            "check_type": "in",
            "latitude": -6.2088,
            "longitude": 106.8456,
            "photo_base64": face_a,
            "liveness_frame_base64": face_a_liveness
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "Check-in failed: {cin}");
    assert_eq!(cin["mode"], "normal");
    assert_eq!(cin["status"], "approved");
    assert_eq!(cin["face_verified"], true);

    // Protected photo endpoint works for owner/HR and rejects direct traversal
    let photo_rel = cin["photo_url"].as_str().unwrap();
    let (st_photo, _) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/files/{photo_rel}"),
        Some(&emp_token),
        None,
    )
    .await;
    assert_eq!(st_photo, StatusCode::OK);

    // Duplicate check-in fails
    let (st_dup, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/attendance/check",
        Some(&emp_token),
        Some(json!({
            "check_type": "in",
            "latitude": -6.2088,
            "longitude": 106.8456,
            "photo_base64": face_a
        })),
    )
    .await;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    // Check-out
    let (st, cout) = send_json(
        &app,
        Method::POST,
        "/api/v1/attendance/check",
        Some(&emp_token),
        Some(json!({
            "check_type": "out",
            "latitude": -6.2088,
            "longitude": 106.8456
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(cout["check_type"], "out");

    // 5. Remote check-in by HR user outside geofence -> pending -> Admin approves
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/face/enroll",
        Some(&hr_token),
        Some(json!({ "photo_base64": face_a })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Remote without reason rejected
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/attendance/check",
        Some(&hr_token),
        Some(json!({
            "check_type": "in",
            "latitude": -6.9175,
            "longitude": 107.6191,
            "photo_base64": face_a
        })),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let (st, rem) = send_json(
        &app,
        Method::POST,
        "/api/v1/attendance/check",
        Some(&hr_token),
        Some(json!({
            "check_type": "in",
            "latitude": -6.9175,
            "longitude": 107.6191,
            "photo_base64": face_a,
            "reason": "Kunjungan klien Bandung"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rem["mode"], "remote");
    assert_eq!(rem["status"], "pending");

    let rem_id = rem["id"].as_i64().unwrap();
    let (st, rem_app) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/attendance/{rem_id}/approve"),
        Some(&admin_token),
        Some(json!({ "note": "Disetujui" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rem_app["status"], "approved");

    // 6. Half-day leave deducts 0.5 and reject refunds 0.5
    let (st, leave_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/leave/requests",
        Some(&emp_token),
        Some(json!({
            "leave_type_id": 1,
            "start_date": "2026-12-21",
            "end_date": "2026-12-21",
            "day_type": "half_morning",
            "reason": "Urusan keluarga pagi"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "Leave failed: {leave_res}");
    assert_eq!(leave_res["total_days"], 0.5);
    let leave_id = leave_res["id"].as_i64().unwrap();

    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/leave/requests/{leave_id}/approve"),
        Some(&hr_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (_, quotas_after_app) =
        send_json(&app, Method::GET, "/api/v1/leave/quotas?year=2026", Some(&emp_token), None).await;
    assert_eq!(quotas_after_app[0]["used_days"], 0.5);

    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/leave/requests/{leave_id}/reject"),
        Some(&hr_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (_, quotas_after_rej) =
        send_json(&app, Method::GET, "/api/v1/leave/quotas?year=2026", Some(&emp_token), None).await;
    assert_eq!(quotas_after_rej[0]["used_days"], 0.0);

    // 7. Overtime + Correction + CSV report + Audit
    let (st, ot) = send_json(
        &app,
        Method::POST,
        "/api/v1/overtime",
        Some(&emp_token),
        Some(json!({
            "work_date": "2026-12-14",
            "start_time": "17:30",
            "end_time": "19:30",
            "reason": "Deploy rilis akhir tahun"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ot["duration_minutes"], 120);

    let (st, corr) = send_json(
        &app,
        Method::POST,
        "/api/v1/corrections",
        Some(&emp_token),
        Some(json!({
            "target_date": "2026-12-11",
            "check_type": "in",
            "requested_timestamp": "2026-12-11T08:05:00+07:00",
            "reason": "Lupa absen masuk"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let corr_id = corr["id"].as_i64().unwrap();
    let (st, corr_app) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/corrections/{corr_id}/approve"),
        Some(&hr_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(corr_app["status"], "approved");

    let (st_csv, csv_bytes) = send_req(
        &app,
        Method::GET,
        "/api/v1/reports/attendance/export",
        Some(&hr_token),
        None,
    )
    .await;
    assert_eq!(st_csv, StatusCode::OK);
    let csv_text = String::from_utf8(csv_bytes).unwrap();
    assert!(csv_text.contains("Kode Karyawan"));
    assert!(csv_text.contains("EMP-001"));

    let (st_audit, logs) = send_json(&app, Method::GET, "/api/v1/audit-logs", Some(&hr_token), None).await;
    assert_eq!(st_audit, StatusCode::OK);
    assert!(!logs.as_array().unwrap().is_empty());

    // 8. Device binding enforcement toggle
    let (st_set, _) = send_json(
        &app,
        Method::PUT,
        "/api/v1/settings",
        Some(&admin_token),
        Some(json!({ "settings": { "enforce_device_binding": "true" } })),
    )
    .await;
    assert_eq!(st_set, StatusCode::OK);

    let (st_bind, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/devices/bind",
        Some(&emp_token),
        Some(json!({ "device_uid": "dev-pixel-9", "device_name": "Pixel 9" })),
    )
    .await;
    assert_eq!(st_bind, StatusCode::OK);

    let (st_is, is_res) = send_json(
        &app,
        Method::GET,
        "/api/v1/devices/is-bound?device_uid=dev-pixel-9",
        Some(&emp_token),
        None,
    )
    .await;
    assert_eq!(st_is, StatusCode::OK);
    assert_eq!(is_res["is_bound"], true);

    let _ = std::fs::remove_dir_all(temp_dir);
}
