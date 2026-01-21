//! # Postgres User Repository Adapter
//! 
//! Implementation of the UserRepository port using SeaORM/Postgres.

use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, 
    Set, DatabaseConnection, PaginatorTrait, QueryOrder
};
use uuid::Uuid;
use chrono::Utc;

use sekolah_core::{Result, Error, ErrorCode};
use sekolah_domain::{
    entities::user::{self, Entity as UserEntity},
    repositories::UserRepository,
    value_objects::PaginationParams,
};

pub struct PostgresUserRepository {
    db: DatabaseConnection,
}

impl PostgresUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl sekolah_domain::repositories::Repository<user::Model, user::CreateUser, user::UpdateUser> for PostgresUserRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<user::Model>> {
        UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_all(&self, params: &PaginationParams) -> Result<(Vec<user::Model>, u64)> {
        let paginator = UserEntity::find()
            .order_by_asc(user::Column::CreatedAt)
            .paginate(&self.db, params.limit());

        let total = paginator
            .num_items()
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        let items = paginator
            .fetch_page(params.page.saturating_sub(1))
            .await
            .map_err(|e| Error::database(e.to_string()))?;

        Ok((items, total))
    }

    async fn create(&self, dto: user::CreateUser) -> Result<user::Model> {
        let active_model = user::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(dto.email),
            username: Set(dto.username),
            password_hash: Set(dto.password), // Handled by service
            first_name: Set(dto.first_name),
            last_name: Set(dto.last_name),
            phone: Set(dto.phone),
            role: Set(dto.role),
            status: Set(user::UserStatus::Pending),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        };

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| {
                if e.to_string().contains("duplicate key") {
                    Error::conflict("User with this email or username already exists")
                } else {
                    Error::database(e.to_string())
                }
            })
    }

    async fn update(&self, id: Uuid, dto: user::UpdateUser) -> Result<user::Model> {
        let user = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("User not found"))?;

        let mut active_model: user::ActiveModel = user.into();
        
        if let Some(email) = dto.email { active_model.email = Set(email); }
        if let Some(username) = dto.username { active_model.username = Set(Some(username)); }
        if let Some(first) = dto.first_name { active_model.first_name = Set(first); }
        if let Some(last) = dto.last_name { active_model.last_name = Set(last); }
        if let Some(phone) = dto.phone { active_model.phone = Set(Some(phone)); }
        if let Some(role) = dto.role { active_model.role = Set(role); }
        if let Some(status) = dto.status { active_model.status = Set(status); }
        
        active_model.updated_at = Set(Utc::now());

        active_model
            .update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let user = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("User not found"))?;

        // Soft delete
        let mut active_model: user::ActiveModel = user.into();
        active_model.deleted_at = Set(Some(Utc::now()));
        active_model.status = Set(user::UserStatus::Inactive);
        
        active_model.update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        Ok(())
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<user::Model>> {
        UserEntity::find()
            .filter(user::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<user::Model>> {
        UserEntity::find()
            .filter(user::Column::Username.eq(username))
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_by_role(&self, role: user::UserRole, params: &PaginationParams) -> Result<(Vec<user::Model>, u64)> {
        let paginator = UserEntity::find()
            .filter(user::Column::Role.eq(role))
            .order_by_asc(user::Column::CreatedAt)
            .paginate(&self.db, params.limit());

        let total = paginator
            .num_items()
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        let items = paginator
            .fetch_page(params.page.saturating_sub(1))
            .await
            .map_err(|e| Error::database(e.to_string()))?;

        Ok((items, total))
    }

    async fn update_password(&self, id: Uuid, password_hash: &str) -> Result<()> {
        let user = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("User not found"))?;

        let mut active_model: user::ActiveModel = user.into();
        active_model.password_hash = Set(password_hash.to_string());
        active_model.updated_at = Set(Utc::now());

        active_model
            .update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        Ok(())
    }

    async fn update_last_login(&self, id: Uuid) -> Result<()> {
         let user = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("User not found"))?;

        let mut active_model: user::ActiveModel = user.into();
        active_model.last_login_at = Set(Some(Utc::now()));

        active_model
            .update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        Ok(())
    }
    
    async fn verify_email(&self, id: Uuid) -> Result<()> {
        let user = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("User not found"))?;

        let mut active_model: user::ActiveModel = user.into();
        active_model.email_verified_at = Set(Some(Utc::now()));
        active_model.status = Set(user::UserStatus::Active);

        active_model
            .update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        Ok(())
    }
}
