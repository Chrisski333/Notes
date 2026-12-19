# AUTEVICO Bureau Notes

<img src="assets/icon/notes-icon.svg" alt="Notes icon" width="96" align="right" />

**Notes** is the note-taking application of the **AUTEVICO Bureau** office suite.
Its design takes cues from Microsoft OneNote (notebooks → sections → pages) and
from Apple Notes (pinned notes, checklists, instant search, "Recently Deleted").

## Features

- Notebooks, sections and pages, each with its own colour
- Rich text: bold, italic, underline, strikethrough, headings, quotes, monospaced text
- Bulleted, numbered and **checklist** lists
- Highlighter colours, tables, links, embedded images (paste)
- Tags, plus the **All Notes**, **Recently Deleted** (30 days) and per-tag views
- Pinning, duplicating and moving pages
- Search as you type across all notes (SQLite FTS5, prefix matching, ignores accents)
- Autosave with no save button
- Light and dark mode; platform-specific look and keyboard shortcuts (Cmd/Ctrl)
- Adaptive layout: three columns on desktops, two on tablets, one on phones
- JSON export and import for backups
- User interface in English, German, French and Dutch. By default the
  system language is used (English if it is not translated). It can be
  changed under Settings (macOS), Tools › Options (Windows), Edit ›
  Preferences (Linux), View › Language (all desktop systems) or the ⋮/⋯ menu
  (Android, iOS/iPadOS)
- Native, translated menu bar that follows each system's conventions; an
  in-app menu on Android and iOS/iPadOS, which have no menu bar
- Windows installer in English, German, French and Dutch. It starts in the
  system language (English otherwise), and the language can be changed in
  the installer

## Supported platforms

| Platform | Minimum version |
|---|---|
| Windows | 11 |
| macOS | 26 |
| iOS / iPadOS | 26 |
| Android | 16 (API 36) |
| Linux | current Arch, Debian/Ubuntu, Fedora and openSUSE based distributions |

## Technology

| Layer | Technology | Why |
|---|---|---|
| Core (`crates/notes-core`) | **Rust**, SQLite (bundled), FTS5, ammonia | Memory safe without a garbage collector (`#![forbid(unsafe_code)]`), native speed, one codebase for all platforms, unit tested |
| App shell (`src-tauri`) | **Tauri 2** (Rust) | Uses each OS's own web view (WebView2, WebKit, Android WebView). Gives small binaries, native dialogs, and mobile and desktop builds from one project |
| User interface (`ui`) | **TypeScript**, HTML, CSS (no framework) | Strictly typed and easy to change. Platform look is applied through CSS (`data-platform`) |

Security measures: all rich text is cleaned in Rust with an allow-list
sanitiser before it is stored. The app uses a strict Content Security Policy
with no inline scripts and no remote content. Every SQL statement is
parameterised. Tauri capabilities are kept to a minimum: no shell and no
general network or file-system access.

## Building

Requirements: Rust (stable, 1.97 or newer), Node.js 26 (LTS) or newer, and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
npm ci
```

```bash
npx tauri dev
```

```bash
npx tauri build
```

`npx tauri build` produces `.deb`, `.rpm` and AppImage packages on Linux,
an NSIS installer on Windows, and `.app` and `.dmg` on macOS.
Arch based distributions can use `packaging/arch/PKGBUILD`.

Mobile builds:

```bash
npx tauri android init && npx tauri android build
```

```bash
npx tauri ios init && npx tauri ios build
```

Tests for the core library:

```bash
cargo test -p notes-core
```

Platform icons are generated from the SVG files in `assets/icon/`:

| File | Used for |
|---|---|
| `notes-icon.svg` | Windows, Linux, in-app logo (original artwork) |
| `notes-icon-macos.svg` | macOS: rounded square on Apple's 1024 px icon grid |
| `notes-icon-ios.svg` | iOS/iPadOS: opaque full-bleed square (the system rounds the corners) |
| `notes-icon-android-*.svg` | Android adaptive icon (background, foreground and monochrome layers) |

```bash
scripts/generate-icons.sh
```

## Translations

All interface texts live in `ui/src/i18n.ts`, with one dictionary per
language. The native menu texts are in `src-tauri/src/menu.rs`, and the
installer languages are set in `src-tauri/tauri.conf.json`
(`bundle.windows.nsis.languages`). TypeScript fails the build if a translation is missing a key or
has an extra one. The welcome notebook created on first start is translated
in `crates/notes-core/src/store.rs` (`WelcomeTexts`). To add a language,
copy the English dictionary, translate it and register it in
`dictionaries`.

## Project layout

```
assets/icon/          application icon (SVG source)
crates/notes-core/    data model, storage, search, sanitising (+ tests)
src-tauri/            Tauri application shell, config, icons
ui/                   HTML, TypeScript and CSS of the user interface
packaging/            Linux desktop entry, Arch PKGBUILD
scripts/              icon generation
```

## License

Copyright © AUTEVICO Bureau contributors.

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version. See [LICENSE](LICENSE).
