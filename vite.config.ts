// SPDX-License-Identifier: GPL-3.0-or-later
// Vite build configuration for the web based user interface.
import { defineConfig } from "vite";

export default defineConfig({
  root: "ui",
  // Relative asset paths work inside the Tauri web view on every platform.
  base: "./",
  publicDir: "../assets/icon",
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { outDir: "../dist", emptyOutDir: true, target: "es2022", sourcemap: false },
});
