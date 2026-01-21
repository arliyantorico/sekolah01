//! # Sekolah Backend Application
//! 
//! Primary entry point for the REST/gRPC/GraphQL API.
//! Validates the Hexagonal Architecture by wiring up adapters to ports.

mod api;
mod di;

use clap::Parser;
use sekolah_core::config::AppConfig;
use sekolah_infrastructure::Database;
use tracing::info;
use std::net::SocketAddr;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Initialize Logger
    tracing_subscriber::fmt::init();
    
    // 2. Load Configuration
    dotenvy::dotenv().ok();
    let config = AppConfig::load()?;
    
    info!("🚀 Starting Sekolah Management System Backend...");
    
    // 3. Infrastructure Setup (Adapters)
    let database = Database::connect(&config.database).await?;
    info!("✅ Database connected");
    
    // 4. Dependency Injection (Wiring)
    let app_state = di::Container::new(database, config.clone()).await?;
    
    // 5. Build Router (Primary Adapter)
    let app = api::router(app_state);
    
    // 6. Start Server
    let addr: SocketAddr = format!("{}:{}", config.server.host, config.server.port).parse()?;
    info!("🌐 Server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}
