//! # Sekolah Core
//! 
//! Core utilities, error handling, and shared types for the School Management System.
//! This crate provides the foundational building blocks used across all services.

pub mod config;
pub mod error;
pub mod result;
pub mod utils;

pub use error::{Error, ErrorCode};
pub use result::Result;

/// Re-exports commonly used types
pub mod prelude {
    pub use crate::error::{Error, ErrorCode};
    pub use crate::result::Result;
    pub use crate::utils::*;
    pub use chrono::{DateTime, Utc};
    pub use serde::{Deserialize, Serialize};
    pub use uuid::Uuid;
}
