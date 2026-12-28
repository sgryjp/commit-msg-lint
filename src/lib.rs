//! This package primarily provides a CLI. Its Rust library API is an implementation detail
//! and is not yet supported as a stable public API.
//! It may change or be removed without notice, including in patch releases.
//! This policy applies to the Rust API, not to the CLI.

pub mod config;
mod input;
pub mod lint;
pub mod schema;
