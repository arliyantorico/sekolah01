//! # Student Entity

use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Gender enum
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "gender")]
pub enum Gender {
    #[sea_orm(string_value = "male")]
    Male,
    #[sea_orm(string_value = "female")]
    Female,
}

/// Student entity
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "students")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    pub user_id: Uuid,
    
    /// Student identification number (NIS/NISN)
    #[sea_orm(unique)]
    pub student_id_number: String,
    
    pub gender: Gender,
    pub date_of_birth: NaiveDate,
    pub place_of_birth: String,
    
    #[sea_orm(nullable)]
    pub religion: Option<String>,
    
    pub address: String,
    
    #[sea_orm(nullable)]
    pub city: Option<String>,
    
    #[sea_orm(nullable)]
    pub postal_code: Option<String>,
    
    /// Current class ID
    #[sea_orm(nullable)]
    pub class_id: Option<Uuid>,
    
    /// Academic year when student enrolled
    pub enrollment_year: i32,
    
    #[sea_orm(nullable)]
    pub graduation_year: Option<i32>,
    
    /// Blood type
    #[sea_orm(nullable)]
    pub blood_type: Option<String>,
    
    /// Health notes
    #[sea_orm(nullable)]
    pub health_notes: Option<String>,
    
    /// Previous school
    #[sea_orm(nullable)]
    pub previous_school: Option<String>,
    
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
        from = "Column::ClassId",
        to = "super::class::Column::Id"
    )]
    Class,
    #[sea_orm(has_many = "super::attendance::Entity")]
    Attendances,
    #[sea_orm(has_many = "super::grade::Entity")]
    Grades,
}

impl Related<super::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl Related<super::class::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Class.def()
    }
}

impl Related<super::attendance::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Attendances.def()
    }
}

impl Related<super::grade::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Grades.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

/// DTO for creating a new student
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateStudent {
    pub user_id: Uuid,
    
    #[validate(length(min = 1, max = 50))]
    pub student_id_number: String,
    
    pub gender: Gender,
    pub date_of_birth: NaiveDate,
    pub place_of_birth: String,
    pub religion: Option<String>,
    pub address: String,
    pub city: Option<String>,
    pub postal_code: Option<String>,
    pub class_id: Option<Uuid>,
    pub enrollment_year: i32,
    pub blood_type: Option<String>,
    pub health_notes: Option<String>,
    pub previous_school: Option<String>,
}

/// DTO for updating a student
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateStudent {
    pub student_id_number: Option<String>,
    pub gender: Option<Gender>,
    pub date_of_birth: Option<NaiveDate>,
    pub place_of_birth: Option<String>,
    pub religion: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub postal_code: Option<String>,
    pub class_id: Option<Uuid>,
    pub enrollment_year: Option<i32>,
    pub graduation_year: Option<i32>,
    pub blood_type: Option<String>,
    pub health_notes: Option<String>,
    pub previous_school: Option<String>,
}
