//! # Phone Number Value Object

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Phone number value object with Indonesian format support
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneNumber {
    value: String,
    formatted: String,
}

impl PhoneNumber {
    /// Create a new phone number, returns None if invalid
    pub fn new(value: impl Into<String>) -> Option<Self> {
        let raw = value.into();
        let normalized = Self::normalize(&raw)?;
        let formatted = Self::format(&normalized);
        
        Some(Self {
            value: normalized,
            formatted,
        })
    }

    /// Normalize phone number (remove spaces, dashes, etc.)
    fn normalize(raw: &str) -> Option<String> {
        // Remove all non-digit characters except leading +
        let cleaned: String = raw.chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect();
        
        // Handle Indonesian formats
        let normalized = if cleaned.starts_with("+62") {
            cleaned
        } else if cleaned.starts_with("62") {
            format!("+{}", cleaned)
        } else if cleaned.starts_with("0") {
            format!("+62{}", &cleaned[1..])
        } else if cleaned.starts_with("8") {
            format!("+62{}", cleaned)
        } else {
            return None;
        };
        
        // Validate length (Indonesian mobile: +62 + 9-12 digits)
        let digits: String = normalized.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() < 10 || digits.len() > 15 {
            return None;
        }
        
        Some(normalized)
    }

    /// Format phone number for display
    fn format(normalized: &str) -> String {
        // Format: +62 812-3456-7890
        let re = Regex::new(r"^\+62(\d{3})(\d{4})(\d+)$").unwrap();
        if let Some(caps) = re.captures(normalized) {
            format!("+62 {}-{}-{}", &caps[1], &caps[2], &caps[3])
        } else {
            normalized.to_string()
        }
    }

    /// Get the raw normalized value
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Get the formatted display value
    pub fn formatted(&self) -> &str {
        &self.formatted
    }

    /// Check if this is a mobile number
    pub fn is_mobile(&self) -> bool {
        self.value.starts_with("+628")
    }
}

impl fmt::Display for PhoneNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.formatted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_indonesian_mobile() {
        let phone = PhoneNumber::new("081234567890");
        assert!(phone.is_some());
        let phone = phone.unwrap();
        assert_eq!(phone.value(), "+6281234567890");
        assert!(phone.is_mobile());
    }

    #[test]
    fn test_international_format() {
        let phone = PhoneNumber::new("+6281234567890");
        assert!(phone.is_some());
    }
}
