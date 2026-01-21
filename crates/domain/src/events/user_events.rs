//! # User Events
//! 
//! Events related to User aggregate.

use super::DomainEvent;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::entities::user::UserRole;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreated {
    pub event_id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub user_id: Uuid,
    pub email: String,
    pub role: UserRole,
}

impl UserCreated {
    pub fn new(user_id: Uuid, email: String, role: UserRole) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now(),
            user_id,
            email,
            role,
        }
    }
}

impl DomainEvent for UserCreated {
    fn event_id(&self) -> Uuid { self.event_id }
    fn event_type(&self) -> &str { "UserCreated" }
    fn occurred_at(&self) -> DateTime<Utc> { self.occurred_at }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRegistered {
    pub event_id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub user_id: Uuid,
    pub email: String,
}

impl UserRegistered {
    pub fn new(user_id: Uuid, email: String) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now(),
            user_id,
            email,
        }
    }
}

impl DomainEvent for UserRegistered {
    fn event_id(&self) -> Uuid { self.event_id }
    fn event_type(&self) -> &str { "UserRegistered" }
    fn occurred_at(&self) -> DateTime<Utc> { self.occurred_at }
}
