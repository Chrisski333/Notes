// SPDX-License-Identifier: GPL-3.0-or-later
//
// Typed wrapper around the Tauri commands defined in src-tauri/src/lib.rs.
// The types mirror crates/notes-core/src/model.rs (serde camelCase).
// Keeping every IPC call in this single module makes the contract between
// frontend and backend easy to review and to keep in sync.

import { invoke } from "@tauri-apps/api/core";

export interface Notebook { id: string; title: string; color: string; position: number; createdAt: number; updatedAt: number; }
export interface Section extends Notebook { notebookId: string; }
export interface PageSummary {
  id: string; sectionId: string; title: string; preview: string;
  pinned: boolean; updatedAt: number; deletedAt: number | null;
}
export interface Page {
  id: string; sectionId: string; title: string; content: string; plainText: string;
  pinned: boolean; position: number; createdAt: number; updatedAt: number;
  deletedAt: number | null; tags: string[];
}
export interface PageUpdate { title?: string; content?: string; pinned?: boolean; tags?: string[]; }
export interface SearchHit { page: PageSummary; notebookTitle: string; sectionTitle: string; snippet: string; }
export interface TagInfo { name: string; count: number; }
/** Stored language choice ("system" or a code) and the language in use. */
/** An available update (desktop only). */
export interface UpdateInfo { version: string; currentVersion: string; notes: string | null; }
/** Download progress of an update. */
export interface UpdateProgress { downloaded: number; total: number | null; }
export interface LanguageInfo { preference: string; language: string; systemLanguage: string; }

/** All backend calls. Errors arrive as rejected promises with a string. */
export const api = {
  listNotebooks: () => invoke<Notebook[]>("list_notebooks"),
  createNotebook: (title: string) => invoke<Notebook>("create_notebook", { title }),
  updateNotebook: (id: string, title?: string, color?: string) => invoke<Notebook>("update_notebook", { id, title, color }),
  deleteNotebook: (id: string) => invoke<void>("delete_notebook", { id }),

  listSections: (notebookId: string) => invoke<Section[]>("list_sections", { notebookId }),
  createSection: (notebookId: string, title: string) => invoke<Section>("create_section", { notebookId, title }),
  updateSection: (id: string, title?: string, color?: string) => invoke<Section>("update_section", { id, title, color }),
  deleteSection: (id: string) => invoke<void>("delete_section", { id }),

  listPages: (sectionId: string) => invoke<PageSummary[]>("list_pages", { sectionId }),
  recentPages: (limit = 200) => invoke<PageSummary[]>("recent_pages", { limit }),
  trashedPages: () => invoke<PageSummary[]>("trashed_pages"),
  pagesWithTag: (tag: string) => invoke<PageSummary[]>("pages_with_tag", { tag }),
  getPage: (id: string) => invoke<Page>("get_page", { id }),
  createPage: (sectionId: string, title = "") => invoke<Page>("create_page", { sectionId, title }),
  updatePage: (id: string, update: PageUpdate) => invoke<Page>("update_page", { id, update }),
  movePage: (id: string, sectionId: string) => invoke<Page>("move_page", { id, sectionId }),
  duplicatePage: (id: string) => invoke<Page>("duplicate_page", { id }),
  trashPage: (id: string) => invoke<void>("trash_page", { id }),
  restorePage: (id: string) => invoke<void>("restore_page", { id }),
  deletePage: (id: string) => invoke<void>("delete_page", { id }),
  emptyTrash: () => invoke<number>("empty_trash"),

  ensureInitialContent: (language: string) => invoke<boolean>("ensure_initial_content", { language }),
  getLanguage: () => invoke<LanguageInfo>("get_language"),
  setLanguage: (preference: string) => invoke<LanguageInfo>("set_language", { preference }),
  getAutoUpdate: () => invoke<boolean>("get_auto_update"),
  setAutoUpdate: (enabled: boolean) => invoke<void>("set_auto_update", { enabled }),
  checkUpdate: () => invoke<UpdateInfo | null>("check_update"),
  installUpdate: () => invoke<void>("install_update"),
  listTags: () => invoke<TagInfo[]>("list_tags"),
  search: (query: string) => invoke<SearchHit[]>("search", { query }),
  exportToFile: (path: string) => invoke<void>("export_to_file", { path }),
  importFromFile: (path: string) => invoke<void>("import_from_file", { path }),
};
