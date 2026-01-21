//! # Grade Entity

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Grade type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "grade_type")]
pub enum GradeType {
    #[sea_orm(string_value = "daily_test")]
    DailyTest,
    #[sea_orm(string_value = "homework")]
    Homework,
    #[sea_orm(string_value = "quiz")]
    Quiz,
    #[sea_orm(string_value = "midterm")]
    Midterm,
    #[sea_orm(string_value = "final")]
    Final,
    #[sea_orm(string_value = "project")]
    Project,
    #[sea_orm(string_value = "practical")]
    Practical,
    #[sea_orm(string_value = "participation")]
    Participation,
}

/// Semester
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "semester")]
pub enum Semester {
    #[sea_orm(string_value = "odd")]
    Odd,
    #[sea_orm(string_value = "even")]
    Even,
}

/// Grade entity
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "grades")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    pub student_id: Uuid,
    pub subject_id: Uuid,
    pub academic_year_id: Uuid,
    pub semester: Semester,
    
    pub grade_type: GradeType,
    
    /// Grade title (e.g., "Chapter 1 Quiz", "Midterm Exam")
    pub title: String,
    
    /// Score (0-100)
    pub score: f64,
    
    /// Maximum possible score
    #[sea_orm(default_value = "100")]
    pub max_score: f64,
    
    /// Weight for final grade calculation (percentage)
    pub weight: f64,
    
    /// Notes/feedback
    #[sea_orm(nullable, column_type = "Text")]
    pub notes: Option<String>,
    
    /// Graded by (teacher user ID)
    pub graded_by: Uuid,
    
    pub graded_at: DateTime<Utc>,
    
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::student::Entity",
        from = "Column::StudentId",
        to = "super::student::Column::Id"
    )]
    Student,
    #[sea_orm(
        belongs_to = "super::subject::Entity",
        from = "Column::SubjectId",
        to = "super::subject::Column::Id"
    )]
    Subject,
    #[sea_orm(
        belongs_to = "super::academic_year::Entity",
        from = "Column::AcademicYearId",
        to = "super::academic_year::Column::Id"
    )]
    AcademicYear,
    #[sea_orm(
        belongs_to = "super::user::Entity",
        from = "Column::GradedBy",
        to = "super::user::Column::Id"
    )]
    GradedByUser,
}

impl Related<super::student::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Student.def()
    }
}

impl Related<super::subject::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Subject.def()
    }
}

impl Related<super::academic_year::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AcademicYear.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
