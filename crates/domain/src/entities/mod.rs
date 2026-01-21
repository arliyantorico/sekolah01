//! # Domain Entities
//! 
//! Core business entities for the School Management System.

pub mod user;
pub mod student;
pub mod teacher;
pub mod class;
pub mod subject;
pub mod schedule;
pub mod attendance;
pub mod grade;
pub mod parent;
pub mod academic_year;

pub use user::*;
pub use student::*;
pub use teacher::*;
pub use class::*;
pub use subject::*;
pub use schedule::*;
pub use attendance::*;
pub use grade::*;
pub use parent::*;
pub use academic_year::*;
