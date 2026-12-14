use crate::error::AppError;
use crate::state::AppState;
use axum::body::Body;
use axum::extract::{ConnectInfo, State};
use axum::http::Request;
use axum::middleware::Next;
use axum::response::Response;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct RateLimiter {
    general_limit: u32,
    login_limit: u32,
    buckets: Arc<Mutex<HashMap<String, (u32, Instant)>>>,
}

impl RateLimiter {
    pub fn new(general_limit: u32, login_limit: u32) -> Self {
        Self {
            general_limit,
            login_limit,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check(&self, key: &str, is_login: bool) -> bool {
        let limit = if is_login {
            self.login_limit
        } else {
            self.general_limit
        };
        let window = Duration::from_secs(60);
        let now = Instant::now();

        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() > 10_000 {
            map.retain(|_, (_, start)| now.duration_since(*start) < window);
        }

        let entry = map.entry(key.to_string()).or_insert((0, now));
        if now.duration_since(entry.1) >= window {
            *entry = (1, now);
            return true;
        }
        if entry.0 >= limit {
            return false;
        }
        entry.0 += 1;
        true
    }
}

fn extract_client_ip(req: &Request<Body>) -> IpAddr {
    if let Some(xff) = req.headers().get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = xff.split(',').next() {
            if let Ok(ip) = first.trim().parse::<IpAddr>() {
                return ip;
            }
        }
    }
    if let Some(ConnectInfo(addr)) = req.extensions().get::<ConnectInfo<SocketAddr>>() {
        return addr.ip();
    }
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

pub async fn rate_limit_middleware(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let path = req.uri().path();
    let is_login = path.ends_with("/auth/login");
    let ip = extract_client_ip(&req);
    let bucket_key = if is_login {
        format!("login:{ip}")
    } else {
        format!("api:{ip}")
    };

    if !state.rate_limiter.check(&bucket_key, is_login) {
        return Err(AppError::TooManyRequests(
            "Terlalu banyak permintaan, coba lagi dalam 1 menit".to_string(),
        ));
    }

    Ok(next.run(req).await)
}
