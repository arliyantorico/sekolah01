//! # Value Objects
//! 
//! Immutable value objects that represent domain concepts.

pub mod email;
pub mod phone;
pub mod pagination;

pub use email::Email;
pub use phone::PhoneNumber;
pub use pagination::*;
