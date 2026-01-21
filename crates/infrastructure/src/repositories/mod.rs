//! # Repositories Implementation

pub mod user_repository;
pub mod student_repository;
pub mod teacher_repository;
pub mod class_repository;

// Re-export implementations
pub use user_repository::PostgresUserRepository;
pub use student_repository::PostgresStudentRepository;
pub use teacher_repository::PostgresTeacherRepository;
pub use class_repository::PostgresClassRepository;
