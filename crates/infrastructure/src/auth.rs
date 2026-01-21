//! # Argon2 & PASETO Auth Adapter
//! 
//! Implementation of AuthService using Argon2 for hashing and PASETO for tokens.

use async_trait::async_trait;
use argon2::{
    password_hash::{
        rand_core::OsRng,
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString
    },
    Argon2
};
use chrono::{Duration, Utc};
use pasetors::{
    keys::SymmetricKey,
    version4::local,
    claims::{Claims, ClaimsValidationRules},
    token::UntrustedToken,
};
use uuid::Uuid;
use sekolah_core::{Result, Error, config::AuthConfig};
use sekolah_domain::{
    services::{AuthService, AuthToken, LoginCredentials},
    entities::user::{self, UserStatus},
    repositories::{UserRepository, Repository},
    events::{EventPublisher, user_events::UserRegistered},
};

pub struct PasetoAuthService {
    user_repository: Box<dyn UserRepository>,
    event_publisher: Box<dyn EventPublisher>,
    config: AuthConfig,
    key: SymmetricKey<4>, // V4 Local key
}

impl PasetoAuthService {
    pub fn new(
        user_repository: Box<dyn UserRepository>, 
        event_publisher: Box<dyn EventPublisher>,
        config: AuthConfig
    ) -> Result<Self> {
        // Derive key from secret (must be 32 bytes)
        // For production, this should be properly derived or loaded
        let key_bytes = config.jwt_secret.as_bytes(); 
        let mut key_arr = [0u8; 32];
        let len = key_bytes.len().min(32);
        key_arr[..len].copy_from_slice(&key_bytes[..len]);
        
        // Pad with zeros if short (Just for demo! Use proper KDF in prod)
        
        let key = SymmetricKey::<4>::from(&key_arr).map_err(|e| Error::internal(e.to_string()))?;

        Ok(Self {
            user_repository,
            event_publisher,
            config,
            key,
        })
    }
}

#[async_trait]
impl AuthService for PasetoAuthService {
    async fn register(&self, user: user::CreateUser) -> Result<user::Model> {
        // 1. Hash password
        let password_hash = self.hash_password(&user.password).await?;
        
        // 2. Create user dto with hash
        let mut user_with_hash = user.clone();
        user_with_hash.password = password_hash;
        
        // 3. Save to repo
        let created_user = self.user_repository.create(user_with_hash).await?;
        
        // 4. Publish event
        let event = UserRegistered::new(created_user.id, created_user.email.clone());
        self.event_publisher.publish(Box::new(event)).await?;
        
        Ok(created_user)
    }
    
    async fn login(&self, credentials: LoginCredentials) -> Result<AuthToken> {
        // 1. Find user
        let user = self.user_repository.find_by_email(&credentials.email).await?
            .ok_or_else(|| Error::unauthorized("Invalid credentials"))?;
            
        // 2. Check status
        if user.status != UserStatus::Active && user.status != UserStatus::Pending {
            return Err(Error::forbidden("Account is disabled"));
        }
        
        // 3. Verify password
        if !self.verify_password(&credentials.password, &user.password_hash).await? {
            return Err(Error::unauthorized("Invalid credentials"));
        }
        
        // 4. Generate tokens
        let now = Utc::now();
        let exp = now + Duration::hours(self.config.access_token_expiry_hours as i64);
        
        let mut claims = Claims::new().map_err(|e| Error::internal(e.to_string()))?;
        claims.subject(&user.id.to_string()).map_err(|e| Error::internal(e.to_string()))?;
        claims.add_additional("role", user.role.to_string()).map_err(|e| Error::internal(e.to_string()))?;
        claims.expiration(&exp.to_rfc3339()).map_err(|e| Error::internal(e.to_string()))?;
        
        let access_token = local::encrypt(&self.key, &claims, None, Some(b"access_token"))
            .map_err(|e| Error::internal(e.to_string()))?;
            
        // Refresh token (simplified for now)
        let refresh_token = Uuid::new_v4().to_string(); 
        
        // 5. Update last login
        self.user_repository.update_last_login(user.id).await?;
        
        Ok(AuthToken {
            access_token,
            refresh_token,
            expires_in: self.config.access_token_expiry_hours * 3600,
        })
    }
    
    async fn refresh_token(&self, _refresh_token: &str) -> Result<AuthToken> {
        // TODO: Implement proper refresh token logic with database storage
        Err(Error::internal("Not implemented"))
    }
    
    async fn logout(&self, _user_id: Uuid) -> Result<()> {
        // Stateless logout (client-side only for now unless we blacklist tokens)
        Ok(())
    }
    
    async fn verify_password(&self, password: &str, hash: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| Error::internal(format!("Password parsing error: {}", e)))?;
            
        Ok(Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok())
    }
    
    async fn hash_password(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| Error::internal(format!("Hashing error: {}", e)))?
            .to_string();
            
        Ok(password_hash)
    }
}
