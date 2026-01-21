//! # Academic Year Entity

use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Academic year entity
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "academic_years")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    /// Academic year name (e.g., "2024/2025")
    #[sea_orm(unique)]
    pub name: String,
    
    /// Start date
    pub start_date: NaiveDate,
    
    /// End date
    pub end_date: NaiveDate,
    
    /// Odd semester start date
    pub odd_semester_start: NaiveDate,
    
    /// Odd semester end date
    pub odd_semester_end: NaiveDate,
    
    /// Even semester start date
    pub even_semester_start: NaiveDate,
    
    /// Even semester end date
    pub even_semester_end: NaiveDate,
    
    /// Is this the current active academic year?
    pub is_current: bool,
    
    #[sea_orm(nullable, column_type = "Text")]
    pub description: Option<String>,
    
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::class::Entity")]
    Classes,
    #[sea_orm(has_many = "super::schedule::Entity")]
    Schedules,
    #[sea_orm(has_many = "super::grade::Entity")]
    Grades,
}

impl Related<super::class::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Classes.def()
    }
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
