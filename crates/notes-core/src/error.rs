// SPDX-License-Identifier: GPL-3.0-or-later

//! Error handling for the core library.
//!
//! All fallible functions of the crate return [`Result<T>`]. The error type is
//! serialisable so that the application shell can forward it to the user
//! interface unchanged (only the human readable message is transferred; no
//! internal paths or database details leak into the UI).

use serde::{Serialize, Serializer};

/// Every error that can be produced by the core library.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// An error reported by the SQLite engine.
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    /// The requested object (notebook, section, page, tag) does not exist.
    #[error("{kind} not found")]
    NotFound {
        /// Human readable name of the object type, e.g. `"page"`.
        kind: &'static str,
    },

    /// The caller supplied an invalid argument (empty title, bad colour...).
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// (De-)serialisation of JSON data (import / export) failed.
    #[error("serialisation error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// File system access failed (export, import, database location).
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;

impl Serialize for Error {
    /// Errors are sent to the frontend as a plain string. This keeps the IPC
    /// contract simple and avoids exposing internal structures.
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
