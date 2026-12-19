// SPDX-License-Identifier: GPL-3.0-or-later
//
// The user interface icon set of AUTEVICO Bureau.
//
// Every icon is a separate SVG file in ui/icons/ (24 × 24 grid, 1.75 px
// round strokes, `currentColor`), so icons automatically take the colour of
// the surrounding text in light mode, dark mode, hover and selection states.
// The files are plain SVG and can be reused by the other applications of
// the suite.
//
// Vite bundles the files at build time (import.meta.glob). They are static
// assets of the application – never user data – and contain no scripts
// (the Content Security Policy would block them anyway).

/// <reference types="vite/client" />

const sources = import.meta.glob("../icons/*.svg", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

/** Icon name ("pin", "trash", ...) -> SVG markup. */
const markup = new Map<string, string>(
  Object.entries(sources).map(([path, svg]) => [path.replace(/^.*\/(.+)\.svg$/, "$1"), svg]),
);

/** Names of all icons in the set. */
export type IconName =
  | "compose" | "plus" | "chevron-left" | "chevron-right" | "chevron-down"
  | "more-horizontal" | "more-vertical" | "list-bullets" | "list-numbers"
  | "checklist" | "highlighter" | "table" | "link" | "pin" | "notes" | "trash"
  | "tag" | "notebook" | "search" | "export" | "import" | "close" | "settings" | "update";

const parser = new DOMParser();

/** Creates a new SVG element of the icon `name`. */
export function icon(name: IconName, className = "icon"): SVGSVGElement {
  const src = markup.get(name);
  if (!src) throw new Error(`unknown icon: ${name}`);
  const svg = parser.parseFromString(src, "image/svg+xml").documentElement as unknown as SVGSVGElement;
  svg.setAttribute("class", className);
  return document.importNode(svg, true);
}

/** Replaces the content of every element with `data-icon="name"` by the icon. */
export function applyIcons(root: ParentNode = document): void {
  for (const el of root.querySelectorAll<HTMLElement>("[data-icon]")) {
    el.replaceChildren(icon(el.dataset.icon as IconName));
  }
}
