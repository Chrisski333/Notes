// SPDX-License-Identifier: GPL-3.0-or-later
//
// Rich text editor based on a `contenteditable` element.
//
// The editor deliberately uses the browser's native editing engine (which is
// mature on all web views: WebView2, WebKit, Android System WebView). The
// produced HTML is cleaned by the Rust backend on every save, so the editor
// itself does not need to be trusted.
//
// Features implemented here:
//   * inline formatting and paragraph styles,
//   * checklists (<ul class="checklist">, toggled by clicking the box),
//   * highlighter colours (<mark class="hl-*">),
//   * tables, links,
//   * plain-text-or-sanitised paste,
//   * change notifications for autosave.

export type ChangeListener = () => void;

export class Editor {
  private listeners: ChangeListener[] = [];

  constructor(private readonly el: HTMLElement) {
    // Every user modification triggers an autosave notification.
    el.addEventListener("input", () => this.emit());

    // Checklist items: a click in the box area (left padding) toggles state.
    el.addEventListener("click", (ev) => {
      const li = (ev.target as HTMLElement).closest("ul.checklist > li");
      if (!(li instanceof HTMLLIElement)) return;
      const rect = li.getBoundingClientRect();
      // The checkbox is drawn by CSS in the first 28px of the item.
      const inBox = document.dir === "rtl" ? ev.clientX > rect.right - 28 : ev.clientX < rect.left + 28;
      if (inBox) {
        li.classList.toggle("checked");
        ev.preventDefault();
        this.emit();
      }
    });

    // Paste: keep simple HTML (sanitised by the backend), drop everything
    // else, and never paste remote images.
    el.addEventListener("paste", (ev) => {
      const data = ev.clipboardData;
      if (!data) return;
      const image = Array.from(data.items).find((i) => i.type.startsWith("image/"));
      if (image) {
        ev.preventDefault();
        const file = image.getAsFile();
        if (file) void this.insertImage(file);
        return;
      }
      const text = data.getData("text/plain");
      if (!data.types.includes("text/html")) return; // default plain paste
      ev.preventDefault();
      // Pasting rich text from other apps often brings a lot of styling.
      // Inserting plain text keeps notes clean; formatting can be reapplied.
      document.execCommand("insertText", false, text);
    });

    // Prefer <p> as the paragraph separator on every engine.
    document.execCommand("defaultParagraphSeparator", false, "p");
  }

  /** Registers a listener that is called after every content change. */
  onChange(fn: ChangeListener): void {
    this.listeners.push(fn);
  }

  private emit(): void {
    for (const l of this.listeners) l();
  }

  /** Replaces the content. Input comes from the backend (already sanitised). */
  setHtml(html: string): void {
    // Safe: the HTML was sanitised by the Rust backend with a strict
    // allow-list before it was stored, and the CSP forbids inline scripts.
    this.el.innerHTML = html || "<p><br></p>";
  }

  getHtml(): string {
    return this.el.innerHTML;
  }

  focus(): void {
    this.el.focus();
  }

  /** Runs a native formatting command (bold, lists, ...). */
  exec(cmd: string, value?: string): void {
    this.el.focus();
    document.execCommand(cmd, false, value);
    this.emit();
  }

  /** Changes the paragraph style of the current block (p, h1, pre, ...). */
  setBlock(tag: string): void {
    this.exec("formatBlock", `<${tag}>`);
  }

  /** Converts the current list into a checklist or back. */
  toggleChecklist(): void {
    this.el.focus();
    let list = this.currentList();
    if (!list) {
      document.execCommand("insertUnorderedList");
      list = this.currentList();
    }
    if (list) {
      if (list.classList.contains("checklist")) list.classList.remove("checklist");
      else list.classList.add("checklist");
    }
    this.emit();
  }

  private currentList(): HTMLUListElement | null {
    const node = window.getSelection()?.anchorNode ?? null;
    const el = node instanceof HTMLElement ? node : node?.parentElement;
    const ul = el?.closest("ul");
    return ul && this.el.contains(ul) ? ul : null;
  }

  /** Wraps the selection in a highlighter mark of the given colour. */
  highlight(color: "yellow" | "green" | "blue" | "pink" | "orange"): void {
    const sel = window.getSelection();
    if (!sel || sel.rangeCount === 0 || sel.isCollapsed) return;
    const range = sel.getRangeAt(0);
    if (!this.el.contains(range.commonAncestorContainer)) return;
    const mark = document.createElement("mark");
    mark.className = `hl-${color}`;
    mark.appendChild(range.extractContents());
    range.insertNode(mark);
    sel.removeAllRanges();
    this.emit();
  }

  /** Inserts an empty table with the given size. */
  insertTable(rows = 3, cols = 3): void {
    const table = document.createElement("table");
    const body = document.createElement("tbody");
    for (let r = 0; r < rows; r++) {
      const tr = document.createElement("tr");
      for (let c = 0; c < cols; c++) {
        const cell = document.createElement(r === 0 ? "th" : "td");
        cell.appendChild(document.createElement("br"));
        tr.appendChild(cell);
      }
      body.appendChild(tr);
    }
    table.appendChild(body);
    this.insertNode(table);
  }

  /** Inserts a link with the given URL around the selection. */
  insertLink(url: string): void {
    // Only allow web and mail links; the backend enforces the same rule.
    if (!/^(https?:\/\/|mailto:)/i.test(url)) url = `https://${url}`;
    const sel = window.getSelection();
    if (sel && !sel.isCollapsed) this.exec("createLink", url);
    else {
      const a = document.createElement("a");
      a.href = url;
      a.textContent = url;
      this.insertNode(a);
    }
  }

  /** Embeds an image file as data URL (no remote references). */
  async insertImage(file: File): Promise<void> {
    if (!/^image\/(png|jpeg|gif|webp)$/.test(file.type)) return;
    if (file.size > 10 * 1024 * 1024) return; // keep the database small
    const url = await new Promise<string>((resolve, reject) => {
      const r = new FileReader();
      r.onload = () => resolve(String(r.result));
      r.onerror = () => reject(r.error);
      r.readAsDataURL(file);
    });
    const img = document.createElement("img");
    img.src = url;
    img.alt = file.name;
    this.insertNode(img);
  }

  /** Inserts a node at the caret (or at the end if there is no caret). */
  private insertNode(node: Node): void {
    const sel = window.getSelection();
    if (sel && sel.rangeCount > 0 && this.el.contains(sel.anchorNode)) {
      const range = sel.getRangeAt(0);
      range.deleteContents();
      range.insertNode(node);
      range.setStartAfter(node);
      range.collapse(true);
    } else {
      this.el.appendChild(node);
    }
    this.emit();
  }
}
