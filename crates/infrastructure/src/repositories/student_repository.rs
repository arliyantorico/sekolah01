//! # Postgres Student Repository Adapter

use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, 
    Set, DatabaseConnection, PaginatorTrait, QueryOrder, ModelTrait
};
use uuid::Uuid;
use chrono::Utc;

use sekolah_core::{Result, Error};
use sekolah_domain::{
    entities::student::{self, Entity as StudentEntity},
    repositories::StudentRepository,
    value_objects::PaginationParams,
};

pub struct PostgresStudentRepository {
    db: DatabaseConnection,
}

impl PostgresStudentRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl sekolah_domain::repositories::Repository<student::Model, student::CreateStudent, student::UpdateStudent> for PostgresStudentRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<student::Model>> {
        StudentEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_all(&self, params: &PaginationParams) -> Result<(Vec<student::Model>, u64)> {
        let paginator = StudentEntity::find()
            .order_by_asc(student::Column::CreatedAt)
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

    async fn create(&self, dto: student::CreateStudent) -> Result<student::Model> {
        let active_model = student::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(dto.user_id),
            student_id_number: Set(dto.student_id_number),
            gender: Set(dto.gender),
            date_of_birth: Set(dto.date_of_birth),
            place_of_birth: Set(dto.place_of_birth),
            religion: Set(dto.religion),
            address: Set(dto.address),
            city: Set(dto.city),
            postal_code: Set(dto.postal_code),
            class_id: Set(dto.class_id),
            enrollment_year: Set(dto.enrollment_year),
            blood_type: Set(dto.blood_type),
            health_notes: Set(dto.health_notes),
            previous_school: Set(dto.previous_school),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        };

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| {
                if e.to_string().contains("duplicate key") {
                    Error::conflict("Student with this ID already exists")
                } else {
                    Error::database(e.to_string())
                }
            })
    }

    async fn update(&self, id: Uuid, dto: student::UpdateStudent) -> Result<student::Model> {
        let student = StudentEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("Student not found"))?;

        let mut active_model: student::ActiveModel = student.into();
        
        if let Some(v) = dto.student_id_number { active_model.student_id_number = Set(v); }
        if let Some(v) = dto.gender { active_model.gender = Set(v); }
        if let Some(v) = dto.date_of_birth { active_model.date_of_birth = Set(v); }
        if let Some(v) = dto.place_of_birth { active_model.place_of_birth = Set(v); }
        if let Some(v) = dto.religion { active_model.religion = Set(Some(v)); }
        if let Some(v) = dto.address { active_model.address = Set(v); }
        if let Some(v) = dto.city { active_model.city = Set(Some(v)); }
        if let Some(v) = dto.postal_code { active_model.postal_code = Set(Some(v)); }
        if let Some(v) = dto.class_id { active_model.class_id = Set(Some(v)); }
        if let Some(v) = dto.enrollment_year { active_model.enrollment_year = Set(v); }
        if let Some(v) = dto.graduation_year { active_model.graduation_year = Set(Some(v)); }
        if let Some(v) = dto.blood_type { active_model.blood_type = Set(Some(v)); }
        if let Some(v) = dto.health_notes { active_model.health_notes = Set(Some(v)); }
        if let Some(v) = dto.previous_school { active_model.previous_school = Set(Some(v)); }
        
        active_model.updated_at = Set(Utc::now());

        active_model
            .update(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let student = StudentEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?
            .ok_or_else(|| Error::not_found("Student not found"))?;

        student.delete(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))?;
            
        Ok(())
    }
}

#[async_trait]
impl StudentRepository for PostgresStudentRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<student::Model>> {
        StudentEntity::find()
            .filter(student::Column::UserId.eq(user_id))
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_by_student_id_number(&self, student_id_number: &str) -> Result<Option<student::Model>> {
        StudentEntity::find()
            .filter(student::Column::StudentIdNumber.eq(student_id_number))
            .one(&self.db)
            .await
            .map_err(|e| Error::database(e.to_string()))
    }

    async fn find_by_class(&self, class_id: Uuid, params: &PaginationParams) -> Result<(Vec<student::Model>, u64)> {
        let paginator = StudentEntity::find()
            .filter(student::Column::ClassId.eq(class_id))
            .order_by_asc(student::Column::StudentIdNumber)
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
}
