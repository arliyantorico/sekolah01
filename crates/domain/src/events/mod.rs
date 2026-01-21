//! # Domain Events
//! 
//! Defines the core event system for the Event-Driven Modulith architecture.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use uuid::Uuid;
use sekolah_core::Result;

/// Base trait for all domain events
pub trait DomainEvent: Debug + Send + Sync + Serialize + for<'de> Deserialize<'de> {
    fn event_id(&self) -> Uuid;
    fn event_type(&self) -> &str;
    fn occurred_at(&self) -> DateTime<Utc>;
}

/// Port: Interface for publishing events (Outbound Port)
#[async_trait]
pub trait EventPublisher: Send + Sync {
    async fn publish(&self, event: Box<dyn DomainEvent>) -> Result<()>;
}

/// Port: Interface for subscribing to events (Inbound Port logic)
#[async_trait]
pub trait EventHandler<E: DomainEvent>: Send + Sync {
    async fn handle(&self, event: E) -> Result<()>;
}
