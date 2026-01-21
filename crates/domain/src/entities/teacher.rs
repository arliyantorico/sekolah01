//! # Teacher Entity

use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use super::student::Gender;

/// Employment status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "employment_status")]
pub enum EmploymentStatus {
    #[sea_orm(string_value = "permanent")]
    Permanent,
    #[sea_orm(string_value = "contract")]
    Contract,
    #[sea_orm(string_value = "parttime")]
    PartTime,
    #[sea_orm(string_value = "probation")]
    Probation,
}

/// Teacher entity
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "teachers")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    pub user_id: Uuid,
    
    /// Employee ID (NIP/NIK)
    #[sea_orm(unique)]
    pub employee_id_number: String,
    
    pub gender: Gender,
    pub date_of_birth: NaiveDate,
    pub place_of_birth: String,
    
    #[sea_orm(nullable)]
    pub religion: Option<String>,
    
    pub address: String,
    
    pub employment_status: EmploymentStatus,
    pub join_date: NaiveDate,
    
    /// Education level (S1, S2, S3, etc.)
    pub education_level: String,
    
    /// Major/specialization
    pub specialization: String,
    
    /// Teaching certificate number
    #[sea_orm(nullable)]
    pub certification_number: Option<String>,
    
    /// Homeroom class ID (if applicable)
    #[sea_orm(nullable)]
    pub homeroom_class_id: Option<Uuid>,
    
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::user::Entity",
        from = "Column::UserId",
        to = "super::user::Column::Id"
    )]
    User,
    #[sea_orm(
        belongs_to = "super::class::Entity",
        from = "Column::HomeroomClassId",
        to = "super::class::Column::Id"
    )]
    HomeroomClass,
    #[sea_orm(has_many = "super::schedule::Entity")]
    Schedules,
}

impl Related<super::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl Related<super::class::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::HomeroomClass.def()
    }
}

impl Related<super::schedule::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Schedules.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

/// DTO for creating a new teacher
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTeacher {
    pub user_id: Uuid,
    
    #[validate(length(min = 1, max = 50))]
    pub employee_id_number: String,
    
    pub gender: Gender,
    pub date_of_birth: NaiveDate,
    pub place_of_birth: String,
    pub religion: Option<String>,
    pub address: String,
    pub employment_status: EmploymentStatus,
    pub join_date: NaiveDate,
    pub education_level: String,
    pub specialization: String,
    pub certification_number: Option<String>,
    pub homeroom_class_id: Option<Uuid>,
}

/// DTO for updating a teacher
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateTeacher {
    pub employee_id_number: Option<String>,
    pub gender: Option<Gender>,
    pub date_of_birth: Option<NaiveDate>,
    pub place_of_birth: Option<String>,
    pub religion: Option<String>,
    pub address: Option<String>,
    pub employment_status: Option<EmploymentStatus>,
    pub join_date: Option<NaiveDate>,
    pub education_level: Option<String>,
    pub specialization: Option<String>,
    pub certification_number: Option<String>,
    pub homeroom_class_id: Option<Uuid>,
}
