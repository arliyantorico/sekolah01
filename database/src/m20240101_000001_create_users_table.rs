use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Create Enums
        manager
            .create_type(
                Type::create()
                    .as_enum(UserRole::Table)
                    .values([
                        UserRole::SuperAdmin,
                        UserRole::Admin,
                        UserRole::Principal,
                        UserRole::VicePrincipal,
                        UserRole::Teacher,
                        UserRole::Staff,
                        UserRole::Student,
                        UserRole::Parent,
                    ])
                    .to_owned(),
            )
            .await?;

        manager
            .create_type(
                Type::create()
                    .as_enum(UserStatus::Table)
                    .values([
                        UserStatus::Active,
                        UserStatus::Inactive,
                        UserStatus::Suspended,
                        UserStatus::Pending,
                    ])
                    .to_owned(),
            )
            .await?;

        // Create Users Table
        manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Users::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Users::Email).string().not_null().unique_key())
                    .col(ColumnDef::new(Users::Username).string().unique_key())
                    .col(ColumnDef::new(Users::PasswordHash).string().not_null())
                    .col(ColumnDef::new(Users::FirstName).string().not_null())
                    .col(ColumnDef::new(Users::LastName).string().not_null())
                    .col(ColumnDef::new(Users::Phone).string())
                    .col(ColumnDef::new(Users::AvatarUrl).string())
                    .col(
                        ColumnDef::new(Users::Role)
                            .enumeration(UserRole::Table, [
                                UserRole::SuperAdmin,
                                UserRole::Admin,
                                UserRole::Principal,
                                UserRole::VicePrincipal,
                                UserRole::Teacher,
                                UserRole::Staff,
                                UserRole::Student,
                                UserRole::Parent,
                            ])
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Users::Status)
                            .enumeration(UserStatus::Table, [
                                UserStatus::Active,
                                UserStatus::Inactive,
                                UserStatus::Suspended,
                                UserStatus::Pending,
                            ])
                            .not_null(),
                    )
                    .col(ColumnDef::new(Users::EmailVerifiedAt).timestamp_with_time_zone())
                    .col(ColumnDef::new(Users::LastLoginAt).timestamp_with_time_zone())
                    .col(
                        ColumnDef::new(Users::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Users::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(ColumnDef::new(Users::DeletedAt).timestamp_with_time_zone())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Users::Table).to_owned())
            .await?;

        manager
            .drop_type(Type::drop().name(UserStatus::Table).to_owned())
            .await?;

        manager
            .drop_type(Type::drop().name(UserRole::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum Users {
    Table,
    Id,
    Email,
    Username,
    PasswordHash,
    FirstName,
    LastName,
    Phone,
    AvatarUrl,
    Role,
    Status,
    EmailVerifiedAt,
    LastLoginAt,
    CreatedAt,
    UpdatedAt,
    DeletedAt,
}

#[derive(Iden)]
pub enum UserRole {
    Table,
    SuperAdmin,
    Admin,
    Principal,
    VicePrincipal,
    Teacher,
    Staff,
    Student,
    Parent,
}

#[derive(Iden)]
pub enum UserStatus {
    Table,
    Active,
    Inactive,
    Suspended,
    Pending,
}
