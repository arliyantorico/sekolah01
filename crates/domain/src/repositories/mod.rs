//! # Repository Traits
//! 
//! Defines repository interfaces for data access.

use async_trait::async_trait;
use sekolah_core::Result;
use uuid::Uuid;

use crate::entities::{user, student, teacher, class};
use crate::value_objects::PaginationParams;

/// Base repository trait
#[async_trait]
pub trait Repository<T, CreateDto, UpdateDto>: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<T>>;
    async fn find_all(&self, params: &PaginationParams) -> Result<(Vec<T>, u64)>;
    async fn create(&self, dto: CreateDto) -> Result<T>;
    async fn update(&self, id: Uuid, dto: UpdateDto) -> Result<T>;
    async fn delete(&self, id: Uuid) -> Result<()>;
}

/// User repository trait
#[async_trait]
pub trait UserRepository: Repository<user::Model, user::CreateUser, user::UpdateUser> {
    async fn find_by_email(&self, email: &str) -> Result<Option<user::Model>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<user::Model>>;
    async fn find_by_role(&self, role: user::UserRole, params: &PaginationParams) -> Result<(Vec<user::Model>, u64)>;
    async fn update_password(&self, id: Uuid, password_hash: &str) -> Result<()>;
    async fn update_last_login(&self, id: Uuid) -> Result<()>;
    async fn verify_email(&self, id: Uuid) -> Result<()>;
}

/// Student repository trait
#[async_trait]
pub trait StudentRepository: Repository<student::Model, student::CreateStudent, student::UpdateStudent> {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<student::Model>>;
    async fn find_by_student_id_number(&self, student_id_number: &str) -> Result<Option<student::Model>>;
    async fn find_by_class(&self, class_id: Uuid, params: &PaginationParams) -> Result<(Vec<student::Model>, u64)>;
}

/// Teacher repository trait
#[async_trait]
pub trait TeacherRepository: Repository<teacher::Model, teacher::CreateTeacher, teacher::UpdateTeacher> {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<teacher::Model>>;
    async fn find_by_employee_id_number(&self, employee_id_number: &str) -> Result<Option<teacher::Model>>;
}

/// Class repository trait
#[async_trait]
pub trait ClassRepository: Repository<class::Model, class::CreateClass, class::UpdateClass> {
    async fn find_by_academic_year(&self, academic_year_id: Uuid) -> Result<Vec<class::Model>>;
    async fn find_by_homeroom_teacher(&self, teacher_id: Uuid) -> Result<Vec<class::Model>>;
}
