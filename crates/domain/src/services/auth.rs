//! # Auth Service Trait

use async_trait::async_trait;
use uuid::Uuid;
use sekolah_core::Result;
use crate::entities::user;

#[derive(Debug, Clone)]
pub struct LoginCredentials {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone)]
pub struct AuthToken {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
}

#[async_trait]
pub trait AuthService: Send + Sync {
    /// Register a new user
    async fn register(&self, user: user::CreateUser) -> Result<user::Model>;
    
    /// Authenticate a user
    async fn login(&self, credentials: LoginCredentials) -> Result<AuthToken>;
    
    /// Refresh access token
    async fn refresh_token(&self, refresh_token: &str) -> Result<AuthToken>;
    
    /// Logout (revoke implementation)
    async fn logout(&self, user_id: Uuid) -> Result<()>;
    
    /// Verify password
    async fn verify_password(&self, password: &str, hash: &str) -> Result<bool>;
    
    /// Hash password
    async fn hash_password(&self, password: &str) -> Result<String>;
}
