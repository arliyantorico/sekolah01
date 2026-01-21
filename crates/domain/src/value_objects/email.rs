//! # Email Value Object

use serde::{Deserialize, Serialize};
use std::fmt;
use validator::Validate;

/// Email value object with built-in validation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct Email {
    #[validate(email)]
    value: String,
}

impl Email {
    /// Create a new email, returns None if invalid
    pub fn new(value: impl Into<String>) -> Option<Self> {
        let email = Self {
            value: value.into().to_lowercase(),
        };
        
        if email.validate().is_ok() {
            Some(email)
        } else {
            None
        }
    }

    /// Get the email value
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Get the domain part of the email
    pub fn domain(&self) -> Option<&str> {
        self.value.split('@').nth(1)
    }

    /// Get the local part of the email
    pub fn local_part(&self) -> Option<&str> {
        self.value.split('@').next()
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl From<Email> for String {
    fn from(email: Email) -> Self {
        email.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_email() {
        let email = Email::new("test@example.com");
        assert!(email.is_some());
        assert_eq!(email.unwrap().domain(), Some("example.com"));
    }

    #[test]
    fn test_invalid_email() {
        let email = Email::new("invalid-email");
        assert!(email.is_none());
    }
}
