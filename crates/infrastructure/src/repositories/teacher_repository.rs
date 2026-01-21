//! # Postgres Teacher Repository Adapter

use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, 
    Set, DatabaseConnection, PaginatorTrait, QueryOrder, ModelTrait
};
use uuid::Uuid;
use chrono::Utc;

use sekolah_core::{Result, Error};
use sekolah_domain::{
    entities::teacher::{self, Entity as TeacherEntity},
    repositories::TeacherRepository,
    value_objects::PaginationParams,
};

pub struct PostgresTeacherRepository {
    db: DatabaseConnection,
}

impl PostgresTeacherRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl sekolah_domain::repositories::Repository<teacher::Model, teacher::CreateTeacher, teacher::UpdateTeacher> for PostgresTeacherRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<teacher::Model>> {
        TeacherEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_all(&self, params: &PaginationParams) -> Result<(Vec<teacher::Model>, u64)> {
        let paginator = TeacherEntity::find()
            .order_by_asc(teacher::Column::CreatedAt)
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

    async fn create(&self, dto: teacher::CreateTeacher) -> Result<teacher::Model> {
        let active_model = teacher::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(dto.user_id),
            employee_id_number: Set(dto.employee_id_number),
            gender: Set(dto.gender),
            date_of_birth: Set(dto.date_of_birth),
            place_of_birth: Set(dto.place_of_birth),
            religion: Set(dto.religion),
            address: Set(dto.address),
            employment_status: Set(dto.employment_status),
            join_date: Set(dto.join_date),
            education_level: Set(dto.education_level),
            specialization: Set(dto.specialization),
            certification_number: Set(dto.certification_number),
            homeroom_class_id: Set(dto.homeroom_class_id),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        };

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| {
                if e.to_string().contains("duplicate key") {
                    Error::conflict("Teacher with this ID already exists")
                } else {
                    Error::database(e.to_string())
                }
            })
    }

    async fn update(&self, id: Uuid, dto: teacher::UpdateTeacher) -> Result<teacher::Model> {
        let teacher = TeacherEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("Teacher not found"))?;

        let mut active_model: teacher::ActiveModel = teacher.into();
        
        if let Some(v) = dto.employee_id_number { active_model.employee_id_number = Set(v); }
        if let Some(v) = dto.gender { active_model.gender = Set(v); }
        if let Some(v) = dto.date_of_birth { active_model.date_of_birth = Set(v); }
        if let Some(v) = dto.place_of_birth { active_model.place_of_birth = Set(v); }
        if let Some(v) = dto.religion { active_model.religion = Set(Some(v)); }
        if let Some(v) = dto.address { active_model.address = Set(v); }
        if let Some(v) = dto.employment_status { active_model.employment_status = Set(v); }
        if let Some(v) = dto.join_date { active_model.join_date = Set(v); }
        if let Some(v) = dto.education_level { active_model.education_level = Set(v); }
        if let Some(v) = dto.specialization { active_model.specialization = Set(v); }
        if let Some(v) = dto.certification_number { active_model.certification_number = Set(Some(v)); }
        if let Some(v) = dto.homeroom_class_id { active_model.homeroom_class_id = Set(Some(v)); }
        
        active_model.updated_at = Set(Utc::now());

        active_model
            .update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let teacher = TeacherEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("Teacher not found"))?;
        
        teacher.delete(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        Ok(())
    }
}

#[async_trait]
impl TeacherRepository for PostgresTeacherRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<teacher::Model>> {
        TeacherEntity::find()
            .filter(teacher::Column::UserId.eq(user_id))
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_by_employee_id_number(&self, employee_id_number: &str) -> Result<Option<teacher::Model>> {
        TeacherEntity::find()
            .filter(teacher::Column::EmployeeIdNumber.eq(employee_id_number))
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }
}
