//! Cross-collection generic state migration framework.
//!
//! Re-exports and documents `stashly-migrations` for consumption by all Phenotype collections
//! (Stashly, Eidolon, PhenoObservability, Sidekick, etc.).
//!
//! This crate provides a collection-agnostic migration system for versioning and transforming
//! any serializable state: database schemas, configuration versions, or state snapshots.
//!
//! # Quick Start
//!
//! ```ignore
//! use phenotype_migrations::{Migration, MigrationRunner, Versioned};
//! use serde::{Serialize, Deserialize};
//!
//! #[derive(Clone, Serialize, Deserialize)]
//! struct MyState { id: String, value: i32, version: String }
//!
//! impl Versioned for MyState {
//!     fn version(&self) -> String { self.version.clone() }
//!     fn set_version(&mut self, v: String) { self.version = v; }
//! }
//!
//! struct AddFieldMigration;
//! impl Migration<MyState, MyState> for AddFieldMigration {
//!     fn migrate(&self, mut state: MyState) -> Result<MyState, String> {
//!         state.version = "2.0".into();
//!         Ok(state)
//!     }
//! }
//!
//! let mut runner = MigrationRunner::new("my_domain");
//! let migrated = tokio::runtime::block_on(runner.apply(
//!     state,
//!     Box::new(AddFieldMigration),
//! ))?;
//! ```

pub use stashly_migrations::{
    Migration, MigrationAudit, MigrationRunner, MigrationStatus, Versioned,
};
