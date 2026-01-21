//! # Sekolah Domain
//! 
//! Domain entities, value objects, and business logic for the School Management System.
//! This crate defines all the core business entities and their behaviors.

pub mod entities;
pub mod value_objects;
pub mod repositories;
pub mod services;

pub use entities::*;
pub mod events;
