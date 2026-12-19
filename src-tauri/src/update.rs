// SPDX-License-Identifier: GPL-3.0-or-later

//! Self-update of the desktop application (Windows, macOS, Linux).
//!
//! How it works:
//! 1. The application asks the update endpoint (a `latest.json` published
//!    with every GitHub release, see `.github/workflows/release.yml`) whether
//!    a newer version exists.
//! 2. If the user agrees, the package for the current platform (NSIS
//!    installer, macOS app archive, AppImage, `.deb` or `.rpm`) is
//!    downloaded and its **signature is verified** with the public key
//!    compiled into the application. Tampered or foreign packages are
//!    rejected, so a compromised download server cannot push malware.
//! 3. The package is installed and the application restarts.
//!
//! The endpoint URL and the public key are not stored in the repository;
//! the release workflow injects them at build time. Builds without them
//! (e.g. local development builds) simply report that updating is not
//! possible.
//!
//! Android and iOS/iPadOS are updated by their app stores; Linux packages
//! built from source (e.g. the Arch PKGBUILD) by the package manager.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime};
use tauri_plugin_updater::UpdaterExt;

/// Information about an available update, sent to the web interface.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    /// The new version, e.g. `0.2.1`.
    version: String,
    /// The installed version.
    current_version: String,
    /// Release notes, if the release has any.
    notes: Option<String>,
}

/// Download progress, emitted as `update-progress` event.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    downloaded: u64,
    total: Option<u64>,
}

/// Checks for an update. Returns `None` when the installed version is the
/// newest one.
#[tauri::command]
pub async fn check_update<R: Runtime>(app: AppHandle<R>) -> Result<Option<UpdateInfo>, String> {
    let update = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    Ok(update.map(|u| UpdateInfo {
        version: u.version.clone(),
        current_version: u.current_version.clone(),
        notes: u.body.clone(),
    }))
}

/// Downloads, verifies and installs the newest version, then restarts the
/// application. Progress is reported through `update-progress` events.
#[tauri::command]
pub async fn install_update<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no update available".to_string())?;

    let mut downloaded: u64 = 0;
    let progress_app = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = progress_app.emit("update-progress", Progress { downloaded, total });
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;

    // On Windows the installer has already closed the application; on the
    // other systems the new version is started here.
    app.restart();
}
