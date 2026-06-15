//! Cross-collection generic state migration framework.
//!
//! Provides a collection-agnostic migration system for versioning and transforming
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
//!     fn migrate(&self, state: MyState) -> Result<MyState, String> {
//!         let mut s = state;
//!         s.version = "2.0".into();
//!         Ok(s)
//!     }
//! }
//!
//! let mut runner = MigrationRunner::new("my_domain");
//! let migrated = tokio::runtime::block_on(runner.apply(
//!     state,
//!     Box::new(AddFieldMigration),
//! ))?;
//! ```

/// Trait for types that carry a version string.
pub trait Versioned {
    /// Return the current version.
    fn version(&self) -> String;
    /// Set the version string.
    fn set_version(&mut self, v: String);
}

/// Trait for a single migration step.
pub trait Migration<In, Out> {
    /// Migrate the given state into the next version.
    fn migrate(&self, state: In) -> Result<Out, String>;
}

/// Tracks the status of a migration.
#[derive(Debug, Clone, Default)]
pub struct MigrationStatus;

/// Audit trail for executed migrations.
#[derive(Debug, Clone, Default)]
pub struct MigrationAudit;

/// Runner that applies migrations to versioned state.
pub struct MigrationRunner {
    domain: String,
}

impl MigrationRunner {
    /// Create a new runner for the given domain.
    pub fn new(domain: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
        }
    }

    /// Apply a migration to the given state.
    pub async fn apply<T, M>(&self, state: T, migration: M) -> Result<T, String>
    where
        M: Migration<T, T>,
    {
        migration.migrate(state)
    }
}
