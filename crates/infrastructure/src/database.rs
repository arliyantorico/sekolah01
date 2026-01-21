//! # Database Module
//! 
//! Manages database connections and migrations.

use sea_orm::{Database as SeaOrmDatabase, DatabaseConnection, ConnectOptions};
use std::time::Duration;
use sekolah_core::{Result, config::DatabaseConfig, Error};

#[derive(Clone)]
pub struct Database {
    pub connection: DatabaseConnection,
}

impl Database {
    /// Connect to the database
    pub async fn connect(config: &DatabaseConfig) -> Result<Self> {
        let mut opt = ConnectOptions::new(&config.url);
        opt.max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .connect_timeout(Duration::from_secs(config.connect_timeout_secs))
            .idle_timeout(Duration::from_secs(8 * 60))
            .max_lifetime(Duration::from_secs(8 * 60))
            .sqlx_logging(true)
            .sqlx_logging_level(log::LevelFilter::Debug);

        let connection = SeaOrmDatabase::connect(opt).await
            .map_err(|e| Error::database(format!("Failed to connect to database: {}", e)))?;

        Ok(Self { connection })
    }

    /// Check health
    pub async fn ping(&self) -> Result<()> {
        self.connection.ping().await
            .map_err(|e| Error::database(format!("Database ping failed: {}", e)))
    }
}
