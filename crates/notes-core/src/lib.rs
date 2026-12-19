// SPDX-License-Identifier: GPL-3.0-or-later
//
// AUTEVICO Bureau Notes - core library.
//
// This crate contains everything that is independent of the operating
// system and of the user interface:
//
// * [`model`]    - the plain data types (notebooks, sections, pages, tags).
// * [`store`]    - persistence in an embedded SQLite database, including a
//                  full text search index (FTS5).
// * [`sanitize`] - a strict allow-list HTML sanitiser that is applied to every
//                  piece of rich text before it is stored or rendered.
// * [`error`]    - the single error type used across the crate.
// * [`i18n`]     - choice of the user interface language.
//
// The organisational structure is inspired by Microsoft OneNote
// (notebook -> section -> page) while the everyday workflow borrows from
// Apple Notes (pinned notes, quick note, checklists, a global search and a
// "Recently Deleted" area).
//
// The crate is written in 100 % safe Rust: `unsafe` code is forbidden below,
// which rules out the classic memory management vulnerabilities
// (use-after-free, buffer overflows, double frees, data races).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Core logic of AUTEVICO Bureau Notes.

pub mod error;
pub mod i18n;
pub mod model;
pub mod sanitize;
pub mod store;

pub use error::{Error, Result};
pub use model::*;
pub use store::Store;
