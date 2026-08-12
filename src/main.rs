// src/main.rs
#![warn(clippy::all)]

mod config;
mod cpk;
mod error;
mod handlers;
mod renderer;

use crate::config::Config;
use axum::{Router, http::Method, routing::get};
use std::net::SocketAddr;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;

#[tokio::main]
async fn main() {
    // Initialize config
    Config::init();
    let config = Config::global();

    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cors = CorsLayer::new()
        .allow_methods([Method::GET])
        .allow_origin(Any);

    // Build routes
    let app = Router::new()
        .route("/v1/depict", get(handlers::get_chemistry))
        // Add HTTP request logging traces
        .layer(TraceLayer::new_for_http())
        .layer(cors);

    // Bind port
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    info!("🟪 RDKit Service listening on http://{}", addr);

    if let Some(dir) = &config.cache_dir {
        info!("📂 File caching enabled. Directory: {}", dir);
    } else {
        info!("⚠️ File caching DISABLED.");
    }

    // Start the service
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
