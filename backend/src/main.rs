use hdir_backend::config::Config;
use hdir_backend::db::init_pool;
use hdir_backend::routes::build_router;
use hdir_backend::seed::run_seed;
use hdir_backend::state::AppState;
use std::net::SocketAddr;
use std::time::Duration;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("hdir_backend=info,tower_http=info")),
        )
        .init();

    let config = Config::from_env().map_err(|e| {
        tracing::error!("Configuration error: {}", e);
        e
    })?;

    std::fs::create_dir_all(config.upload_dir.join("selfies"))?;
    std::fs::create_dir_all(config.upload_dir.join("attachments"))?;

    let pool = init_pool(&config.database_url, 5).await?;
    run_seed(&pool).await?;

    // Background hourly cleanup for expired/revoked refresh tokens
    let cleanup_pool = pool.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3600));
        loop {
            interval.tick().await;
            let now = chrono::Utc::now().to_rfc3339();
            if let Err(e) = sqlx::query(
                "DELETE FROM refresh_tokens WHERE revoked = 1 OR expires_at < ?",
            )
            .bind(&now)
            .execute(&cleanup_pool)
            .await
            {
                tracing::warn!("Refresh token cleanup failed: {}", e);
            }
        }
    });

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    let state = AppState::new(pool, config);
    let app = build_router(state);

    tracing::info!("HDIR Rust backend listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
