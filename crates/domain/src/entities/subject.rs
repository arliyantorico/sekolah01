//! # Subject Entity

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Subject category
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "subject_category")]
pub enum SubjectCategory {
    #[sea_orm(string_value = "mandatory")]
    Mandatory,
    #[sea_orm(string_value = "elective")]
    Elective,
    #[sea_orm(string_value = "extracurricular")]
    Extracurricular,
    #[sea_orm(string_value = "local_content")]
    LocalContent,
}

/// Subject entity
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "subjects")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    /// Subject code (e.g., "MAT", "ENG", "PHY")
    #[sea_orm(unique)]
    pub code: String,
    
    /// Subject name (e.g., "Mathematics", "English")
    pub name: String,
    
    pub category: SubjectCategory,
    
    /// Credit hours per week
    pub credit_hours: i32,
    
    /// Description/syllabus overview
    #[sea_orm(nullable, column_type = "Text")]
    pub description: Option<String>,
    
    /// Minimum passing grade (KKM)
    pub minimum_passing_grade: i32,
    
    pub is_active: bool,
    
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::schedule::Entity")]
    Schedules,
    #[sea_orm(has_many = "super::grade::Entity")]
    Grades,
}

impl Related<super::schedule::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Schedules.def()
    }
}

impl Related<super::grade::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Grades.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
