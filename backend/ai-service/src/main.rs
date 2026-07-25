mod llm;
mod observability;
mod runtime;
mod ws;
mod disinformation;
mod deepfake;

use axum::routing::get;
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let telemetry = observability::init();

    let llm_provider = llm::LlmProvider::from_env();
    tracing::info!(provider = %llm_provider.description(), "AI provider configured");
    let registry = std::sync::Arc::new(runtime::Registry::new());
    registry.register_tool(std::sync::Arc::new(runtime::RoleTransitionTool));
    registry.register_tool(std::sync::Arc::new(deepfake::MediaAnalysisTool::from_env()));
    registry.register_tool(std::sync::Arc::new(deepfake::AdaptiveDifficultyTool::from_env()));
    registry.set_memory(std::sync::Arc::new(runtime::InMemoryMemory::default()));
    let llm_state = ws::AppState {
        provider: std::sync::Arc::new(llm_provider),
        registry,
    };

    let app = Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/health", get(health))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(llm_state);

    let host = std::env::var("ZCLAW_HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port: u16 = std::env::var("ZCLAW_PORT")
        .unwrap_or_else(|_| "8081".into())
        .parse()
        .unwrap();

    let listener = tokio::net::TcpListener::bind(format!("{host}:{port}"))
        .await
        .unwrap();

    tracing::info!("ZeroClaw AI service listening on {host}:{port}");
    tracing::info!("WebSocket endpoint: ws://{host}:{port}/ws");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
    telemetry.shutdown();
}

async fn health() -> &'static str {
    "ok"
}

async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::warn!(error = %error, "Failed to install shutdown signal handler");
    }
}
