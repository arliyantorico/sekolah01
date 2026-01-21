//! # API Router
//! 
//! Defines the HTTP routes and middlewares.

use axum::{
    Router,
    routing::{get, post},
};
use crate::di::AppState;

mod auth_handler;
// mod user_handler;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .nest("/api/v1/auth", auth_routes())
        .with_state(state)
}

async fn health_check() -> &'static str {
    "OK"
}

fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(auth_handler::login))
        .route("/register", post(auth_handler::register))
}
