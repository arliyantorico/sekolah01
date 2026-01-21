//! # Dependency Injection Container
//! 
//! Manages the lifecycle and wiring of all application services.

use std::sync::Arc;
use sekolah_infrastructure::{Database, repositories::PostgresUserRepository, auth::PasetoAuthService};
use sekolah_domain::{
    repositories::UserRepository,
    services::AuthService,
    events::EventPublisher,
};
use sekolah_core::config::AppConfig;
use sekolah_core::Result;

// Simplified In-Memory Event Bus for now
pub struct InMemoryEventBus;
#[async_trait::async_trait]
impl EventPublisher for InMemoryEventBus {
    async fn publish(&self, event: Box<dyn sekolah_domain::events::DomainEvent>) -> Result<()> {
        tracing::info!("📢 Event Published: [{}] {:?}", event.event_type(), event);
        // TODO: Dispatch to handlers
        Ok(())
    }
}

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub auth_service: Arc<dyn AuthService>,
    pub user_repository: Arc<dyn UserRepository>,
}

pub struct Container;

impl Container {
    pub async fn new(db: Database, config: AppConfig) -> Result<AppState> {
        let event_bus = Box::new(InMemoryEventBus);
        let user_repo = PostgresUserRepository::new(db.connection.clone());
        
        let auth_service = PasetoAuthService::new(
            Box::new(user_repo.clone()), // Clone for auth service own usage
            event_bus,
            config.auth
        )?;

        Ok(AppState {
            auth_service: Arc::new(auth_service),
            user_repository: Arc::new(user_repo),
        })
    }
}
