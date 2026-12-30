//! Núcleo de SOLES.
//!
//! Este crate no conoce la interfaz gráfica ni la red: solo el libro contable,
//! SQLite, el registro de cambios y la exportación. La app de escritorio, el hub
//! y Android implementan el mismo contrato de datos y de sincronización.

mod error;
mod model;
mod store;

pub use error::{Result, SolesError};
pub use model::*;
pub use store::*;

pub const APP_NAME: &str = "SOLES";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SCHEMA_VERSION: i64 = 2;
