mod llm;
mod ws;
mod runtime;

use axum::Router;
use axum::routing::get;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let llm_provider = llm::LlmProvider::from_env();
    tracing::info!(provider = %llm_provider.description(), "AI provider configured");
    let registry = std::sync::Arc::new(runtime::Registry::new());
    registry.register_tool(std::sync::Arc::new(runtime::RoleTransitionTool));
    registry.set_memory(std::sync::Arc::new(runtime::InMemoryMemory::default()));
    let llm_state = ws::AppState { provider: std::sync::Arc::new(llm_provider), registry };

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
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "ok"
}
