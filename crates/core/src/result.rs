//! # Result Type Alias
//! 
//! Provides a convenient Result type alias for the application.

use crate::error::Error;

/// Standard Result type for the application
pub type Result<T> = std::result::Result<T, Error>;
