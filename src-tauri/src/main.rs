// SPDX-License-Identifier: GPL-3.0-or-later
//! Desktop entry point (Linux, macOS, Windows). Mobile platforms call
//! `autevico_notes_lib::run` directly through the generated mobile entry.

// Hide the console window of release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

fn main() {
    autevico_notes_lib::run();
}
