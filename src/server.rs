use crate::{config::Config, routes::health::health, state::AppState};
use axum::{Router, routing::get};
use std::sync::Arc;

pub fn run_server(config: Config) -> Router {
    let state = AppState {
        config: Arc::new(config),
    };

    Router::new()
        .route("/health", get(health))
        .with_state(state)
}
