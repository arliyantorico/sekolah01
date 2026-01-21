//! # Class Entity

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Grade level
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "grade_level")]
pub enum GradeLevel {
    #[sea_orm(string_value = "7")]
    Grade7,
    #[sea_orm(string_value = "8")]
    Grade8,
    #[sea_orm(string_value = "9")]
    Grade9,
    #[sea_orm(string_value = "10")]
    Grade10,
    #[sea_orm(string_value = "11")]
    Grade11,
    #[sea_orm(string_value = "12")]
    Grade12,
}

/// Class entity (e.g., "10-A", "11 IPA 1")
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "classes")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    /// Class name (e.g., "10-A", "11 IPA 1")
    pub name: String,
    
    pub grade_level: GradeLevel,
    
    /// Academic year ID
    pub academic_year_id: Uuid,
    
    /// Homeroom teacher ID
    #[sea_orm(nullable)]
    pub homeroom_teacher_id: Option<Uuid>,
    
    /// Room/location
    #[sea_orm(nullable)]
    pub room: Option<String>,
    
    /// Maximum capacity
    pub capacity: i32,
    
    /// Class description
    #[sea_orm(nullable)]
    pub description: Option<String>,
    
    pub is_active: bool,
    
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::academic_year::Entity",
        from = "Column::AcademicYearId",
        to = "super::academic_year::Column::Id"
    )]
    AcademicYear,
    #[sea_orm(
        belongs_to = "super::teacher::Entity",
        from = "Column::HomeroomTeacherId",
        to = "super::teacher::Column::Id"
    )]
    HomeroomTeacher,
    #[sea_orm(has_many = "super::student::Entity")]
    Students,
    #[sea_orm(has_many = "super::schedule::Entity")]
    Schedules,
}

impl Related<super::academic_year::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AcademicYear.def()
    }
}

impl Related<super::teacher::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::HomeroomTeacher.def()
    }
}

impl Related<super::student::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Students.def()
    }
}

impl Related<super::schedule::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Schedules.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

/// DTO for creating a new class
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateClass {
    #[validate(length(min = 1, max = 50))]
    pub name: String,
    
    pub grade_level: GradeLevel,
    pub academic_year_id: Uuid,
    pub homeroom_teacher_id: Option<Uuid>,
    pub room: Option<String>,
    
    #[validate(range(min = 1, max = 100))]
    pub capacity: i32,
    
    pub description: Option<String>,
}

/// DTO for updating a class
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateClass {
    pub name: Option<String>,
    pub grade_level: Option<GradeLevel>,
    pub academic_year_id: Option<Uuid>,
    pub homeroom_teacher_id: Option<Uuid>,
    pub room: Option<String>,
    pub capacity: Option<i32>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}
