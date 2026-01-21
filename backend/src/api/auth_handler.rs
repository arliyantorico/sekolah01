//! # Auth Handlers

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
};
use sekolah_domain::{
    services::LoginCredentials,
    entities::user::CreateUser,
};
use sekolah_core::ApiError;
use crate::di::AppState;

pub async fn login(
    State(state): State<AppState>,
    Json(credentials): Json<LoginCredentials>,
) -> impl IntoResponse {
    match state.auth_service.login(credentials).await {
        Ok(token) => (StatusCode::OK, Json(token)).into_response(),
        Err(e) => {
            let api_error: ApiError = e.into();
            (StatusCode::from_u16(api_error.error.code.http_status()).unwrap(), Json(api_error)).into_response()
        }
    }
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> impl IntoResponse {
    match state.auth_service.register(payload).await {
        Ok(user) => {
             // Convert to user response to hide sensitive data
             let response: sekolah_domain::entities::user::UserResponse = user.into();
             (StatusCode::CREATED, Json(response)).into_response()
        },
        Err(e) => {
            let api_error: ApiError = e.into();
            (StatusCode::from_u16(api_error.error.code.http_status()).unwrap(), Json(api_error)).into_response()
        }
    }
}
