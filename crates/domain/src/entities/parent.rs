//! # Parent/Guardian Entity

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Relationship to student
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "parent_relationship")]
pub enum ParentRelationship {
    #[sea_orm(string_value = "father")]
    Father,
    #[sea_orm(string_value = "mother")]
    Mother,
    #[sea_orm(string_value = "guardian")]
    Guardian,
    #[sea_orm(string_value = "grandparent")]
    Grandparent,
    #[sea_orm(string_value = "sibling")]
    Sibling,
    #[sea_orm(string_value = "other")]
    Other,
}

/// Parent entity
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "parents")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    pub user_id: Uuid,
    
    /// National ID number (NIK)
    #[sea_orm(nullable)]
    pub national_id: Option<String>,
    
    pub occupation: String,
    
    #[sea_orm(nullable)]
    pub workplace: Option<String>,
    
    pub address: String,
    
    /// Secondary phone
    #[sea_orm(nullable)]
    pub secondary_phone: Option<String>,
    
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
}

impl Related<super::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

/// Junction table for parent-student relationship
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "parent_students")]
pub struct ParentStudentModel {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    
    pub parent_id: Uuid,
    pub student_id: Uuid,
    pub relationship: ParentRelationship,
    
    /// Is this the primary contact for the student?
    pub is_primary_contact: bool,
    
    /// Is this parent authorized to pick up the student?
    pub can_pickup: bool,
    
    pub created_at: DateTime<Utc>,
}
