// SPDX-License-Identifier: GPL-3.0-or-later
//
// Application controller of the user interface.
//
// Responsibilities:
//   * render the three columns (sidebar, page list, editor),
//   * keep the selection state (which notebook / section / folder / page),
//   * save edits automatically (debounced), so there is no "Save" button –
//     the behaviour users know from OneNote and Apple Notes,
//   * keyboard shortcuts, context menus, search, import / export.
//
// Security note: user data is only ever inserted with `textContent` or as
// attribute values; the only `innerHTML` assignment is in Editor.setHtml
// for content that the backend has sanitised.

import { api, type Notebook, type PageSummary, type Page, type Section } from "./api";
import { Editor } from "./editor";
import { applyPlatform, usesMetaKey } from "./platform";
import { open, save } from "@tauri-apps/plugin-dialog";

// ----------------------------------------------------------------------
// State
// ----------------------------------------------------------------------

/** What the page list currently shows. */
type ListSource =
  | { kind: "section"; section: Section }
  | { kind: "all" }
  | { kind: "trash" }
  | { kind: "tag"; tag: string }
  | { kind: "search"; query: string };

const state = {
  notebooks: [] as Notebook[],
  sections: new Map<string, Section[]>(), // notebook id -> sections
  expanded: new Set<string>(), // expanded notebook ids
  source: { kind: "all" } as ListSource,
  pages: [] as PageSummary[],
  page: null as Page | null,
};

const platform = applyPlatform();
const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const editor = new Editor($("editor"));

/** Creates an element with optional class and text (never HTML). */
function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}

/** Shows a short, non-blocking message at the bottom of the window. */
function toast(msg: string): void {
  const t = $("toast");
  t.textContent = msg;
  t.classList.add("show");
  window.setTimeout(() => t.classList.remove("show"), 2500);
}

/** Runs an async action and reports errors as toast instead of crashing. */
async function guard(fn: () => Promise<unknown>): Promise<void> {
  try {
    await fn();
  } catch (e) {
    console.error(e);
    toast(String(e));
  }
}

const dateFmt = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });
const shortFmt = new Intl.DateTimeFormat(undefined, { dateStyle: "short" });

/** Switches the visible column on phones ("sidebar" | "list" | "editor"). */
function setView(view: "sidebar" | "list" | "editor"): void {
  $("app").dataset.view = view;
}

// ----------------------------------------------------------------------
// Small modal helpers (native prompt() is not available in every web view)
// ----------------------------------------------------------------------

interface MenuItem { label: string; action: () => void; danger?: boolean; }

/** Shows a context menu at the given position. */
function showMenu(x: number, y: number, items: MenuItem[]): void {
  const menu = $("menu");
  menu.replaceChildren();
  for (const it of items) {
    const b = el("button", it.danger ? "danger" : "", it.label);
    b.setAttribute("role", "menuitem");
    b.addEventListener("click", () => { hideMenu(); it.action(); });
    menu.appendChild(b);
  }
  menu.hidden = false;
  // Keep the menu inside the window.
  const r = menu.getBoundingClientRect();
  menu.style.left = `${Math.min(x, window.innerWidth - r.width - 8)}px`;
  menu.style.top = `${Math.min(y, window.innerHeight - r.height - 8)}px`;
  (menu.firstElementChild as HTMLElement | null)?.focus();
}

function hideMenu(): void {
  $("menu").hidden = true;
}

/** Asks for a line of text in a small popover. Resolves null on cancel. */
function askText(title: string, initial = ""): Promise<string | null> {
  return new Promise((resolve) => {
    const menu = $("menu");
    menu.replaceChildren();
    const label = el("div", "menu-title", title);
    const input = el("input");
    input.value = initial;
    const ok = el("button", "primary", "OK");
    const done = (v: string | null) => { hideMenu(); resolve(v); };
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") done(input.value.trim());
      if (e.key === "Escape") done(null);
    });
    ok.addEventListener("click", () => done(input.value.trim()));
    menu.append(label, input, ok);
    menu.hidden = false;
    menu.style.left = `${window.innerWidth / 2 - 150}px`;
    menu.style.top = "25%";
    input.focus();
    input.select();
  });
}

/** Asks for confirmation of a destructive action. */
function confirmAction(title: string, label: string): Promise<boolean> {
  return new Promise((resolve) => {
    const menu = $("menu");
    menu.replaceChildren(el("div", "menu-title", title));
    const yes = el("button", "danger", label);
    const no = el("button", "", "Cancel");
    yes.addEventListener("click", () => { hideMenu(); resolve(true); });
    no.addEventListener("click", () => { hideMenu(); resolve(false); });
    menu.append(yes, no);
    menu.hidden = false;
    menu.style.left = `${window.innerWidth / 2 - 150}px`;
    menu.style.top = "25%";
    no.focus();
  });
}

// ----------------------------------------------------------------------
// Sidebar
// ----------------------------------------------------------------------

async function loadSidebar(): Promise<void> {
  state.notebooks = await api.listNotebooks();
  for (const nb of state.notebooks) state.sections.set(nb.id, await api.listSections(nb.id));
  if (state.expanded.size === 0 && state.notebooks[0]) state.expanded.add(state.notebooks[0].id);
  renderSidebar();
  await renderTags();
}

function isActive(src: ListSource): boolean {
  const cur = state.source;
  if (cur.kind !== src.kind) return false;
  if (cur.kind === "section" && src.kind === "section") return cur.section.id === src.section.id;
  if (cur.kind === "tag" && src.kind === "tag") return cur.tag === src.tag;
  return true;
}

function treeItem(label: string, src: ListSource, opts: { color?: string; icon?: string; indent?: number } = {}): HTMLLIElement {
  const li = el("li", isActive(src) ? "active" : "");
  li.tabIndex = 0;
  li.style.paddingInlineStart = `${8 + (opts.indent ?? 0) * 16}px`;
  if (opts.color) {
    const dot = el("span", "dot");
    dot.style.background = opts.color; // validated #rrggbb from the backend
    li.appendChild(dot);
  } else if (opts.icon) {
    li.appendChild(el("span", "ico", opts.icon));
  }
  li.appendChild(el("span", "label", label));
  const select = () => void guard(() => selectSource(src));
  li.addEventListener("click", select);
  li.addEventListener("keydown", (e) => { if (e.key === "Enter") select(); });
  return li;
}

function renderSidebar(): void {
  const smart = $("smart");
  smart.replaceChildren(
    treeItem("All Notes", { kind: "all" }, { icon: "🗒" }),
    treeItem("Recently Deleted", { kind: "trash" }, { icon: "🗑" }),
  );

  const list = $("notebooks");
  list.replaceChildren();
  for (const nb of state.notebooks) {
    const open = state.expanded.has(nb.id);
    const li = el("li", "notebook");
    li.tabIndex = 0;
    const twisty = el("span", "twisty", open ? "▾" : "▸");
    const dot = el("span", "book");
    dot.style.background = nb.color;
    li.append(twisty, dot, el("span", "label", nb.title));
    li.addEventListener("click", () => {
      if (open) state.expanded.delete(nb.id); else state.expanded.add(nb.id);
      renderSidebar();
    });
    li.addEventListener("contextmenu", (e) => { e.preventDefault(); notebookMenu(nb, e.clientX, e.clientY); });
    list.appendChild(li);

    if (!open) continue;
    for (const sec of state.sections.get(nb.id) ?? []) {
      const item = treeItem(sec.title, { kind: "section", section: sec }, { color: sec.color, indent: 1 });
      item.addEventListener("contextmenu", (e) => { e.preventDefault(); sectionMenu(sec, e.clientX, e.clientY); });
      list.appendChild(item);
    }
    const add = el("li", "add", "+ Section");
    add.style.paddingInlineStart = "24px";
    add.addEventListener("click", () => void guard(async () => {
      const title = await askText("New section");
      if (title === null) return;
      const sec = await api.createSection(nb.id, title);
      await loadSidebar();
      await selectSource({ kind: "section", section: sec });
    }));
    list.appendChild(add);
  }
}

function notebookMenu(nb: Notebook, x: number, y: number): void {
  showMenu(x, y, [
    { label: "Rename…", action: () => void guard(async () => {
      const t = await askText("Rename notebook", nb.title);
      if (t) { await api.updateNotebook(nb.id, t); await loadSidebar(); }
    }) },
    { label: "Delete notebook…", danger: true, action: () => void guard(async () => {
      if (!(await confirmAction(`Delete “${nb.title}” and all its pages?`, "Delete"))) return;
      await api.deleteNotebook(nb.id);
      await loadSidebar();
      await selectSource({ kind: "all" });
    }) },
  ]);
}

function sectionMenu(sec: Section, x: number, y: number): void {
  showMenu(x, y, [
    { label: "Rename…", action: () => void guard(async () => {
      const t = await askText("Rename section", sec.title);
      if (t) { await api.updateSection(sec.id, t); await loadSidebar(); }
    }) },
    { label: "Delete section…", danger: true, action: () => void guard(async () => {
      if (!(await confirmAction(`Delete “${sec.title}” and all its pages?`, "Delete"))) return;
      await api.deleteSection(sec.id);
      await loadSidebar();
      await selectSource({ kind: "all" });
    }) },
  ]);
}

async function renderTags(): Promise<void> {
  const ul = $("tags");
  ul.replaceChildren();
  for (const t of await api.listTags()) {
    const li = treeItem(`#${t.name}`, { kind: "tag", tag: t.name });
    li.appendChild(el("span", "count", String(t.count)));
    ul.appendChild(li);
  }
}

// ----------------------------------------------------------------------
// Page list
// ----------------------------------------------------------------------

async function selectSource(src: ListSource): Promise<void> {
  await flushSave();
  state.source = src;
  renderSidebar();
  await renderTags();
  await loadPages();
  setView("list");
}

async function loadPages(): Promise<void> {
  const src = state.source;
  const title = $("list-title");
  const ul = $("pages");
  ul.replaceChildren();
  $("list-footer").replaceChildren();
  ($("add-page") as HTMLButtonElement).disabled = src.kind === "trash";

  if (src.kind === "search") {
    title.textContent = `Search: ${src.query}`;
    const hits = await api.search(src.query);
    state.pages = hits.map((h) => h.page);
    for (const h of hits) ul.appendChild(pageItem(h.page, `${h.notebookTitle} › ${h.sectionTitle}`, h.snippet));
    if (!hits.length) ul.appendChild(el("li", "empty", "No results"));
    return;
  }
  switch (src.kind) {
    case "section": title.textContent = src.section.title; state.pages = await api.listPages(src.section.id); break;
    case "all": title.textContent = "All Notes"; state.pages = await api.recentPages(); break;
    case "trash": title.textContent = "Recently Deleted"; state.pages = await api.trashedPages(); break;
    case "tag": title.textContent = `#${src.tag}`; state.pages = await api.pagesWithTag(src.tag); break;
  }
  for (const p of state.pages) ul.appendChild(pageItem(p));
  if (!state.pages.length) ul.appendChild(el("li", "empty", src.kind === "trash" ? "Trash is empty" : "No pages"));
  if (src.kind === "trash" && state.pages.length) {
    const b = el("button", "link-btn danger", "Empty trash");
    b.addEventListener("click", () => void guard(async () => {
      if (!(await confirmAction("Permanently delete all pages in the trash?", "Delete all"))) return;
      await api.emptyTrash();
      await loadPages();
    }));
    $("list-footer").appendChild(b);
  }
}

/**
 * Renders one entry of the page list. `snippet` (search results) contains
 * \u0002 / \u0003 markers around matches, which are turned into <mark>
 * elements here – no HTML is ever parsed from the snippet.
 */
function pageItem(p: PageSummary, context?: string, snippet?: string): HTMLLIElement {
  const li = el("li", p.id === state.page?.id ? "active" : "");
  li.tabIndex = 0;
  const head = el("div", "page-head");
  if (p.pinned) head.appendChild(el("span", "pin", "📌"));
  head.appendChild(el("span", "page-title", p.title || "New page"));
  li.appendChild(head);
  const sub = el("div", "page-sub");
  sub.appendChild(el("span", "date", shortFmt.format(p.updatedAt)));
  const prev = el("span", "preview");
  if (snippet) {
    snippet.split("\u0002").forEach((part, i) => {
      if (i === 0) { prev.append(part); return; }
      const [hit, rest = ""] = part.split("\u0003");
      prev.append(el("mark", "", hit), rest);
    });
  } else prev.textContent = p.preview;
  sub.appendChild(prev);
  li.appendChild(sub);
  if (context) li.appendChild(el("div", "context", context));
  li.addEventListener("click", () => void guard(() => openPage(p.id)));
  li.addEventListener("keydown", (e) => { if (e.key === "Enter") void guard(() => openPage(p.id)); });
  li.addEventListener("contextmenu", (e) => { e.preventDefault(); pageMenu(p, e.clientX, e.clientY); });
  return li;
}

function pageMenu(p: PageSummary, x: number, y: number): void {
  if (p.deletedAt !== null) {
    showMenu(x, y, [
      { label: "Restore", action: () => void guard(async () => { await api.restorePage(p.id); await loadPages(); }) },
      { label: "Delete permanently", danger: true, action: () => void guard(async () => {
        await api.deletePage(p.id); closePage(); await loadPages();
      }) },
    ]);
    return;
  }
  const moveTargets: MenuItem[] = [];
  for (const nb of state.notebooks)
    for (const s of state.sections.get(nb.id) ?? [])
      if (s.id !== p.sectionId)
        moveTargets.push({ label: `Move to ${nb.title} › ${s.title}`, action: () => void guard(async () => {
          await api.movePage(p.id, s.id); await loadPages();
        }) });
  showMenu(x, y, [
    { label: p.pinned ? "Unpin" : "Pin", action: () => void guard(async () => {
      await api.updatePage(p.id, { pinned: !p.pinned }); await loadPages();
      if (state.page?.id === p.id) await openPage(p.id);
    }) },
    { label: "Duplicate", action: () => void guard(async () => { await api.duplicatePage(p.id); await loadPages(); }) },
    ...moveTargets,
    { label: "Delete", danger: true, action: () => void guard(async () => {
      await api.trashPage(p.id); if (state.page?.id === p.id) closePage(); await loadPages();
    }) },
  ]);
}

// ----------------------------------------------------------------------
// Editor & autosave
// ----------------------------------------------------------------------

let saveTimer: number | undefined;
let dirty = false;

/** Schedules an autosave 600 ms after the last keystroke. */
function scheduleSave(): void {
  dirty = true;
  window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => void guard(flushSave), 600);
}

/** Writes pending changes immediately (before switching pages, closing...). */
async function flushSave(): Promise<void> {
  window.clearTimeout(saveTimer);
  if (!dirty || !state.page) return;
  dirty = false;
  const title = ($("page-title") as HTMLInputElement).value;
  const updated = await api.updatePage(state.page.id, { title, content: editor.getHtml() });
  state.page = updated;
  renderMeta();
  // Refresh the matching list entry without rebuilding the whole list.
  const idx = state.pages.findIndex((p) => p.id === updated.id);
  if (idx >= 0) {
    const fresh = { ...state.pages[idx], title: updated.title, preview: updated.plainText.slice(0, 140).replace(/\n/g, " "), updatedAt: updated.updatedAt };
    state.pages[idx] = fresh;
    $("pages").children[idx]?.replaceWith(pageItem(fresh));
  }
}

editor.onChange(scheduleSave);
$("page-title").addEventListener("input", scheduleSave);
$("page-title").addEventListener("keydown", (e) => {
  if (e.key === "Enter") { e.preventDefault(); editor.focus(); }
});

async function openPage(id: string): Promise<void> {
  await flushSave();
  const page = await api.getPage(id);
  state.page = page;
  $("empty-state").hidden = true;
  $("page").hidden = false;
  ($("page-title") as HTMLInputElement).value = page.title;
  editor.setHtml(page.content);
  const readOnly = page.deletedAt !== null;
  $("editor").contentEditable = readOnly ? "false" : "true";
  ($("page-title") as HTMLInputElement).readOnly = readOnly;
  $("pin").setAttribute("aria-pressed", String(page.pinned));
  renderMeta();
  renderPageTags();
  for (const li of $("pages").children) li.classList.toggle("active", false);
  const idx = state.pages.findIndex((p) => p.id === id);
  $("pages").children[idx]?.classList.add("active");
  setView("editor");
}

function closePage(): void {
  state.page = null;
  $("page").hidden = true;
  $("empty-state").hidden = false;
}

function renderMeta(): void {
  if (!state.page) return;
  $("page-meta").textContent = dateFmt.format(state.page.updatedAt);
}

/** Renders the tag chips under the title, plus an inline "add tag" input. */
function renderPageTags(): void {
  const row = $("page-tags");
  row.replaceChildren();
  const page = state.page;
  if (!page) return;
  for (const t of page.tags) {
    const chip = el("span", "chip", `#${t}`);
    const x = el("button", "chip-x", "×");
    x.title = "Remove tag";
    x.addEventListener("click", () => void guard(() => setTags(page.tags.filter((o) => o !== t))));
    chip.appendChild(x);
    row.appendChild(chip);
  }
  const input = el("input", "tag-input");
  input.placeholder = "+ tag";
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && input.value.trim()) void guard(() => setTags([...page.tags, input.value]));
  });
  row.appendChild(input);
}

async function setTags(tags: string[]): Promise<void> {
  if (!state.page) return;
  await flushSave();
  state.page = await api.updatePage(state.page.id, { tags });
  renderPageTags();
  await renderTags();
}

/** Creates a page in the current section (or the first section). */
async function newPage(): Promise<void> {
  await flushSave();
  let section: Section | undefined;
  if (state.source.kind === "section") section = state.source.section;
  else for (const nb of state.notebooks) { section ??= state.sections.get(nb.id)?.[0]; }
  if (!section) {
    const nb = state.notebooks[0] ?? (await api.createNotebook("My Notebook"));
    section = await api.createSection(nb.id, "Quick Notes");
    await loadSidebar();
  }
  const page = await api.createPage(section.id);
  if (state.source.kind === "trash" || state.source.kind === "search") state.source = { kind: "section", section };
  await loadPages();
  await openPage(page.id);
  ($("page-title") as HTMLInputElement).focus();
}

// ----------------------------------------------------------------------
// Toolbar
// ----------------------------------------------------------------------

for (const b of document.querySelectorAll<HTMLButtonElement>("[data-cmd]")) {
  // mousedown + preventDefault keeps the text selection in the editor.
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", () => editor.exec(b.dataset.cmd!));
}
$("block-style").addEventListener("change", (e) => editor.setBlock((e.target as HTMLSelectElement).value));
$("checklist").addEventListener("mousedown", (e) => e.preventDefault());
$("checklist").addEventListener("click", () => editor.toggleChecklist());
$("highlight").addEventListener("mousedown", (e) => e.preventDefault());
$("highlight").addEventListener("click", (e) => {
  const colors = ["yellow", "green", "blue", "pink", "orange"] as const;
  showMenu((e as MouseEvent).clientX, (e as MouseEvent).clientY + 16,
    colors.map((c) => ({ label: c[0].toUpperCase() + c.slice(1), action: () => editor.highlight(c) })));
});
$("table").addEventListener("click", () => editor.insertTable());
$("link").addEventListener("mousedown", (e) => e.preventDefault());
$("link").addEventListener("click", () => void guard(async () => {
  // Remember the selection, the popover input takes the focus.
  const sel = window.getSelection();
  const range = sel && sel.rangeCount ? sel.getRangeAt(0).cloneRange() : null;
  const url = await askText("Link address");
  if (!url) return;
  if (range) { sel!.removeAllRanges(); sel!.addRange(range); }
  editor.insertLink(url);
}));
$("pin").addEventListener("click", () => void guard(async () => {
  if (!state.page) return;
  await flushSave();
  state.page = await api.updatePage(state.page.id, { pinned: !state.page.pinned });
  $("pin").setAttribute("aria-pressed", String(state.page.pinned));
  await loadPages();
}));
$("page-menu").addEventListener("click", (e) => {
  const p = state.pages.find((x) => x.id === state.page?.id);
  if (p) pageMenu(p, (e as MouseEvent).clientX - 200, (e as MouseEvent).clientY + 16);
});
$("add-page").addEventListener("click", () => void guard(newPage));
$("add-notebook").addEventListener("click", () => void guard(async () => {
  const title = await askText("New notebook");
  if (title === null) return;
  const nb = await api.createNotebook(title);
  await api.createSection(nb.id, "New Section");
  state.expanded.add(nb.id);
  await loadSidebar();
}));
$("back-to-sidebar").addEventListener("click", () => setView("sidebar"));
$("back-to-list").addEventListener("click", () => void guard(async () => { await flushSave(); setView("list"); }));

// Search with a small debounce for "search as you type".
let searchTimer: number | undefined;
$("search").addEventListener("input", (e) => {
  const q = (e.target as HTMLInputElement).value.trim();
  window.clearTimeout(searchTimer);
  searchTimer = window.setTimeout(() => void guard(() => selectSource(q ? { kind: "search", query: q } : { kind: "all" })), 200);
});

// Import / export use the native file dialogs.
$("export").addEventListener("click", () => void guard(async () => {
  await flushSave();
  const path = await save({ defaultPath: "notes-backup.json", filters: [{ name: "Notes backup", extensions: ["json"] }] });
  if (path) { await api.exportToFile(path); toast("Export complete"); }
}));
$("import").addEventListener("click", () => void guard(async () => {
  const path = await open({ multiple: false, filters: [{ name: "Notes backup", extensions: ["json"] }] });
  if (typeof path === "string") { await api.importFromFile(path); await loadSidebar(); await loadPages(); toast("Import complete"); }
}));

// ----------------------------------------------------------------------
// Global keyboard shortcuts (Cmd on Apple platforms, Ctrl elsewhere)
// ----------------------------------------------------------------------

document.addEventListener("keydown", (e) => {
  const mod = usesMetaKey(platform) ? e.metaKey : e.ctrlKey;
  if (e.key === "Escape") hideMenu();
  if (!mod) return;
  const k = e.key.toLowerCase();
  if (k === "n" && !e.shiftKey) { e.preventDefault(); void guard(newPage); }
  else if (k === "f" && e.shiftKey) { e.preventDefault(); ($("search") as HTMLInputElement).focus(); }
  else if (k === "l" && e.shiftKey) { e.preventDefault(); editor.toggleChecklist(); }
  else if (k === "s") { e.preventDefault(); void guard(flushSave); } // habit: explicit save
  else if (/^[1-3]$/.test(k) && e.altKey) { e.preventDefault(); editor.setBlock(`h${k}`); }
});
document.addEventListener("click", (e) => {
  const menu = $("menu");
  if (!menu.hidden && !menu.contains(e.target as Node) && !(e.target as HTMLElement).closest("#highlight,#page-menu")) hideMenu();
});
// Never lose edits when the window is hidden or closed (mobile backgrounding).
document.addEventListener("visibilitychange", () => { if (document.hidden) void guard(flushSave); });
window.addEventListener("beforeunload", () => void flushSave());

// ----------------------------------------------------------------------
// Start-up
// ----------------------------------------------------------------------

void guard(async () => {
  await loadSidebar();
  await selectSource({ kind: "all" });
  if (state.pages[0] && window.innerWidth >= 700) await openPage(state.pages[0].id);
});
