// SPDX-License-Identifier: GPL-3.0-or-later
//
// Platform adaptation.
//
// The detected platform is written to <html data-platform="..."> so the
// stylesheet can adapt fonts, corner radii, spacing and control sizes to the
// conventions of each operating system (e.g. Fluent on Windows, the Apple
// Human Interface Guidelines on macOS/iOS, Material on Android, GNOME/KDE
// neutral styling on Linux). Light/dark mode follows the system via the
// `prefers-color-scheme` media query in the CSS.

export type Platform = "windows" | "macos" | "ios" | "android" | "linux";

/** Detects the operating system from the web view's user agent. */
export function detectPlatform(): Platform {
  const ua = navigator.userAgent;
  if (/Android/i.test(ua)) return "android";
  if (/iPhone|iPad|iPod/i.test(ua)) return "ios";
  // iPadOS reports itself as "Macintosh" but has a touch screen.
  if (/Macintosh/i.test(ua)) return navigator.maxTouchPoints > 1 ? "ios" : "macos";
  if (/Windows/i.test(ua)) return "windows";
  return "linux";
}

/** True on Apple platforms, where the primary modifier key is Cmd. */
export function usesMetaKey(p: Platform): boolean {
  return p === "macos" || p === "ios";
}

/** Applies the platform attribute and returns the platform. */
export function applyPlatform(): Platform {
  const p = detectPlatform();
  document.documentElement.dataset.platform = p;
  return p;
}
