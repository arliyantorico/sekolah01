//! # Postgres Class Repository Adapter

use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, 
    Set, DatabaseConnection, PaginatorTrait, QueryOrder, ModelTrait
};
use uuid::Uuid;
use chrono::Utc;

use sekolah_core::{Result, Error};
use sekolah_domain::{
    entities::class::{self, Entity as ClassEntity},
    repositories::ClassRepository,
    value_objects::PaginationParams,
};

pub struct PostgresClassRepository {
    db: DatabaseConnection,
}

impl PostgresClassRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl sekolah_domain::repositories::Repository<class::Model, class::CreateClass, class::UpdateClass> for PostgresClassRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<class::Model>> {
        ClassEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_all(&self, params: &PaginationParams) -> Result<(Vec<class::Model>, u64)> {
        let paginator = ClassEntity::find()
            .order_by_asc(class::Column::Name)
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

    async fn create(&self, dto: class::CreateClass) -> Result<class::Model> {
        let active_model = class::ActiveModel {
            id: Set(Uuid::new_v4()),
            name: Set(dto.name),
            grade_level: Set(dto.grade_level),
            academic_year_id: Set(dto.academic_year_id),
            homeroom_teacher_id: Set(dto.homeroom_teacher_id),
            room: Set(dto.room),
            capacity: Set(dto.capacity),
            description: Set(dto.description),
            is_active: Set(true),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        };

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| {
                if e.to_string().contains("duplicate key") {
                    Error::conflict("Class with this name already exists")
                } else {
                    Error::database(e.to_string())
                }
            })
    }

    async fn update(&self, id: Uuid, dto: class::UpdateClass) -> Result<class::Model> {
        let class = ClassEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("Class not found"))?;

        let mut active_model: class::ActiveModel = class.into();
        
        if let Some(v) = dto.name { active_model.name = Set(v); }
        if let Some(v) = dto.grade_level { active_model.grade_level = Set(v); }
        if let Some(v) = dto.academic_year_id { active_model.academic_year_id = Set(v); }
        if let Some(v) = dto.homeroom_teacher_id { active_model.homeroom_teacher_id = Set(Some(v)); }
        if let Some(v) = dto.room { active_model.room = Set(Some(v)); }
        if let Some(v) = dto.capacity { active_model.capacity = Set(v); }
        if let Some(v) = dto.description { active_model.description = Set(Some(v)); }
        if let Some(v) = dto.is_active { active_model.is_active = Set(v); }
        
        active_model.updated_at = Set(Utc::now());

        active_model
            .update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let class = ClassEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("Class not found"))?;
        
        class.delete(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        Ok(())
    }
}

#[async_trait]
impl ClassRepository for PostgresClassRepository {
    async fn find_by_academic_year(&self, academic_year_id: Uuid) -> Result<Vec<class::Model>> {
        ClassEntity::find()
            .filter(class::Column::AcademicYearId.eq(academic_year_id))
            .order_by_asc(class::Column::Name)
            .all(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_by_homeroom_teacher(&self, teacher_id: Uuid) -> Result<Vec<class::Model>> {
        ClassEntity::find()
            .filter(class::Column::HomeroomTeacherId.eq(teacher_id))
            .all(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }
}
