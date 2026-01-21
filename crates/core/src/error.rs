//! # Error Handling Module
//! 
//! Provides standardized error types for the entire application.
//! Uses `thiserror` for library errors and integrates with `anyhow` for application errors.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Error codes for categorizing errors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    // Authentication & Authorization (1xxx)
    Unauthorized = 1001,
    Forbidden = 1002,
    InvalidToken = 1003,
    TokenExpired = 1004,
    InvalidCredentials = 1005,

    // Validation Errors (2xxx)
    ValidationFailed = 2001,
    InvalidInput = 2002,
    MissingField = 2003,
    InvalidFormat = 2004,

    // Resource Errors (3xxx)
    NotFound = 3001,
    AlreadyExists = 3002,
    Conflict = 3003,

    // Database Errors (4xxx)
    DatabaseError = 4001,
    ConnectionFailed = 4002,
    QueryFailed = 4003,
    TransactionFailed = 4004,

    // External Service Errors (5xxx)
    ExternalServiceError = 5001,
    TimeoutError = 5002,
    NetworkError = 5003,

    // Internal Errors (9xxx)
    InternalError = 9001,
    ConfigurationError = 9002,
    UnknownError = 9999,
}

impl ErrorCode {
    /// Returns the HTTP status code associated with this error code
    pub fn http_status(&self) -> u16 {
        match self {
            ErrorCode::Unauthorized | ErrorCode::InvalidToken | ErrorCode::TokenExpired => 401,
            ErrorCode::Forbidden => 403,
            ErrorCode::NotFound => 404,
            ErrorCode::AlreadyExists | ErrorCode::Conflict => 409,
            ErrorCode::ValidationFailed | ErrorCode::InvalidInput | 
            ErrorCode::MissingField | ErrorCode::InvalidFormat | 
            ErrorCode::InvalidCredentials => 400,
            ErrorCode::DatabaseError | ErrorCode::ConnectionFailed |
            ErrorCode::QueryFailed | ErrorCode::TransactionFailed |
            ErrorCode::InternalError | ErrorCode::ConfigurationError |
            ErrorCode::UnknownError => 500,
            ErrorCode::ExternalServiceError | ErrorCode::TimeoutError |
            ErrorCode::NetworkError => 502,
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// Main error type for the application
#[derive(Debug, thiserror::Error)]
pub struct Error {
    pub code: ErrorCode,
    pub message: String,
    #[source]
    pub source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl Error {
    /// Creates a new error with the given code and message
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            source: None,
        }
    }

    /// Creates a new error with a source error
    pub fn with_source(
        code: ErrorCode, 
        message: impl Into<String>, 
        source: impl std::error::Error + Send + Sync + 'static
    ) -> Self {
        Self {
            code,
            message: message.into(),
            source: Some(Box::new(source)),
        }
    }

    // Convenience constructors
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Unauthorized, message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Forbidden, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::NotFound, message)
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::ValidationFailed, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Conflict, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InternalError, message)
    }

    pub fn database(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::DatabaseError, message)
    }
}

/// API Error response format
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiError {
    pub success: bool,
    pub error: ApiErrorDetail,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiErrorDetail {
    pub code: ErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl From<&Error> for ApiError {
    fn from(error: &Error) -> Self {
        Self {
            success: false,
            error: ApiErrorDetail {
                code: error.code,
                message: error.message.clone(),
                details: None,
            },
        }
    }
}

impl From<Error> for ApiError {
    fn from(error: Error) -> Self {
        ApiError::from(&error)
    }
}
