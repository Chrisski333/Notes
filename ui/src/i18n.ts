// SPDX-License-Identifier: GPL-3.0-or-later
//
// Internationalisation of the user interface.
//
// Supported languages: English (fallback), German, French and Dutch.
// By default the language of the operating system is used (English if it
// is not translated); the user can choose another one in the settings. The
// choice is stored by the backend, which also localises the native menu.
//
// Usage:
//   * in TypeScript: t("key") or t("key", { name: value }) for placeholders
//     written as {name} in the translations,
//   * in index.html: data-i18n="key" (text), data-i18n-placeholder="key",
//     data-i18n-title="key" and data-i18n-aria="key" (aria-label);
//     these are filled in by applyTranslations().
//
// To add a language, copy the `en` dictionary, translate the values and
// register it in `dictionaries`. TypeScript checks that every language has
// exactly the same keys as English.

const en = {
  "menu.label": "Menu",
  "settings.title": "Settings",
  "settings.open": "Settings…",
  "settings.language": "Language",
  "settings.languageSystem": "System language ({name})",
  "about.title": "About",
  "about.text": "AUTEVICO Bureau Notes {version}\nLicensed under the GNU General Public License, version 3 or later.",
  // Sidebar
  "suite": "AUTEVICO Bureau",
  "app.name": "Notes",
  "search.placeholder": "Search all notes",
  "search.label": "Search",
  "nav.notebooks": "Notebooks",
  "nav.tags": "Tags",
  "nav.allNotes": "All Notes",
  "nav.recentlyDeleted": "Recently Deleted",
  "notebook.new": "New notebook",
  "notebook.rename": "Rename notebook",
  "notebook.delete": "Delete notebook…",
  "notebook.default": "My Notebook",
  "section.new": "New section",
  "section.add": "+ Section",
  "section.rename": "Rename section",
  "section.delete": "Delete section…",
  "section.default": "New Section",
  "section.quickNotes": "Quick Notes",
  "export": "Export…",
  "import": "Import…",
  "export.done": "Export complete",
  "import.done": "Import complete",
  "backup.filter": "Notes backup",
  "backup.filename": "notes-backup.json",

  // Page list
  "list.pages": "Pages",
  "list.notes": "Notes",
  "list.search": "Search: {query}",
  "list.noResults": "No results",
  "list.noPages": "No pages",
  "list.trashEmpty": "Trash is empty",
  "trash.empty": "Empty trash",
  "trash.confirm": "Permanently delete all pages in the trash?",
  "trash.confirmButton": "Delete all",
  "page.new": "New page",
  "page.newShortcut": "New page (Ctrl+N)",
  "page.pin": "Pin",
  "page.unpin": "Unpin",
  "page.pinTitle": "Pin page",
  "page.duplicate": "Duplicate",
  "page.moveTo": "Move to {target}",
  "page.restore": "Restore",
  "page.deletePermanently": "Delete permanently",
  "page.more": "More",

  // Generic actions
  "action.rename": "Rename…",
  "action.delete": "Delete",
  "action.cancel": "Cancel",
  "action.ok": "OK",
  "action.back": "Back",
  "confirm.deleteWithPages": "Delete “{title}” and all its pages?",

  // Editor
  "editor.label": "Editor",
  "editor.empty": "Select or create a page.",
  "editor.titlePlaceholder": "Title",
  "editor.titleLabel": "Page title",
  "editor.contentLabel": "Page content",
  "tag.add": "+ tag",
  "tag.remove": "Remove tag",
  "toolbar.bold": "Bold (Ctrl+B)",
  "toolbar.italic": "Italic (Ctrl+I)",
  "toolbar.underline": "Underline (Ctrl+U)",
  "toolbar.strike": "Strikethrough",
  "toolbar.style": "Paragraph style",
  "toolbar.bullets": "Bulleted list",
  "toolbar.numbers": "Numbered list",
  "toolbar.checklist": "Checklist (Ctrl+Shift+L)",
  "toolbar.highlight": "Highlight",
  "toolbar.table": "Insert table",
  "toolbar.link": "Insert link",
  "toolbar.linkPrompt": "Link address",
  "style.body": "Body",
  "style.title": "Title",
  "style.heading": "Heading",
  "style.subheading": "Subheading",
  "style.mono": "Monospaced",
  "style.quote": "Quote",
  "color.yellow": "Yellow",
  "color.green": "Green",
  "color.blue": "Blue",
  "color.pink": "Pink",
  "color.orange": "Orange",
};

/** Every translation key. */
export type Key = keyof typeof en;
/** A complete dictionary: TypeScript reports missing or extra keys. */
type Dictionary = Record<Key, string>;

const de: Dictionary = {
  "menu.label": "Menü",
  "settings.title": "Einstellungen",
  "settings.open": "Einstellungen …",
  "settings.language": "Sprache",
  "settings.languageSystem": "Systemsprache ({name})",
  "about.title": "Über",
  "about.text": "AUTEVICO Bureau Notizen {version}\nLizenziert unter der GNU General Public License, Version 3 oder neuer.",
  "suite": "AUTEVICO Bureau",
  "app.name": "Notizen",
  "search.placeholder": "Alle Notizen durchsuchen",
  "search.label": "Suchen",
  "nav.notebooks": "Notizbücher",
  "nav.tags": "Schlagwörter",
  "nav.allNotes": "Alle Notizen",
  "nav.recentlyDeleted": "Zuletzt gelöscht",
  "notebook.new": "Neues Notizbuch",
  "notebook.rename": "Notizbuch umbenennen",
  "notebook.delete": "Notizbuch löschen …",
  "notebook.default": "Mein Notizbuch",
  "section.new": "Neuer Abschnitt",
  "section.add": "+ Abschnitt",
  "section.rename": "Abschnitt umbenennen",
  "section.delete": "Abschnitt löschen …",
  "section.default": "Neuer Abschnitt",
  "section.quickNotes": "Schnelle Notizen",
  "export": "Exportieren …",
  "import": "Importieren …",
  "export.done": "Export abgeschlossen",
  "import.done": "Import abgeschlossen",
  "backup.filter": "Notizen-Sicherung",
  "backup.filename": "notizen-sicherung.json",
  "list.pages": "Seiten",
  "list.notes": "Notizen",
  "list.search": "Suche: {query}",
  "list.noResults": "Keine Treffer",
  "list.noPages": "Keine Seiten",
  "list.trashEmpty": "Der Papierkorb ist leer",
  "trash.empty": "Papierkorb leeren",
  "trash.confirm": "Alle Seiten im Papierkorb endgültig löschen?",
  "trash.confirmButton": "Alle löschen",
  "page.new": "Neue Seite",
  "page.newShortcut": "Neue Seite (Strg+N)",
  "page.pin": "Anheften",
  "page.unpin": "Lösen",
  "page.pinTitle": "Seite anheften",
  "page.duplicate": "Duplizieren",
  "page.moveTo": "Verschieben nach {target}",
  "page.restore": "Wiederherstellen",
  "page.deletePermanently": "Endgültig löschen",
  "page.more": "Mehr",
  "action.rename": "Umbenennen …",
  "action.delete": "Löschen",
  "action.cancel": "Abbrechen",
  "action.ok": "OK",
  "action.back": "Zurück",
  "confirm.deleteWithPages": "„{title}“ mit allen Seiten löschen?",
  "editor.label": "Editor",
  "editor.empty": "Wähle eine Seite aus oder erstelle eine neue.",
  "editor.titlePlaceholder": "Titel",
  "editor.titleLabel": "Seitentitel",
  "editor.contentLabel": "Seiteninhalt",
  "tag.add": "+ Schlagwort",
  "tag.remove": "Schlagwort entfernen",
  "toolbar.bold": "Fett (Strg+B)",
  "toolbar.italic": "Kursiv (Strg+I)",
  "toolbar.underline": "Unterstrichen (Strg+U)",
  "toolbar.strike": "Durchgestrichen",
  "toolbar.style": "Absatzformat",
  "toolbar.bullets": "Aufzählung",
  "toolbar.numbers": "Nummerierte Liste",
  "toolbar.checklist": "Checkliste (Strg+Umschalt+L)",
  "toolbar.highlight": "Hervorheben",
  "toolbar.table": "Tabelle einfügen",
  "toolbar.link": "Link einfügen",
  "toolbar.linkPrompt": "Linkadresse",
  "style.body": "Text",
  "style.title": "Titel",
  "style.heading": "Überschrift",
  "style.subheading": "Unterüberschrift",
  "style.mono": "Festbreitenschrift",
  "style.quote": "Zitat",
  "color.yellow": "Gelb",
  "color.green": "Grün",
  "color.blue": "Blau",
  "color.pink": "Rosa",
  "color.orange": "Orange",
};

const fr: Dictionary = {
  "menu.label": "Menu",
  "settings.title": "Réglages",
  "settings.open": "Réglages…",
  "settings.language": "Langue",
  "settings.languageSystem": "Langue du système ({name})",
  "about.title": "À propos",
  "about.text": "AUTEVICO Bureau Notes {version}\nSous licence GNU General Public License, version 3 ou ultérieure.",
  "suite": "AUTEVICO Bureau",
  "app.name": "Notes",
  "search.placeholder": "Rechercher…",
  "search.label": "Rechercher",
  "nav.notebooks": "Blocs-notes",
  "nav.tags": "Étiquettes",
  "nav.allNotes": "Toutes les notes",
  "nav.recentlyDeleted": "Suppressions récentes",
  "notebook.new": "Nouveau bloc-notes",
  "notebook.rename": "Renommer le bloc-notes",
  "notebook.delete": "Supprimer le bloc-notes…",
  "notebook.default": "Mon bloc-notes",
  "section.new": "Nouvelle section",
  "section.add": "+ Section",
  "section.rename": "Renommer la section",
  "section.delete": "Supprimer la section…",
  "section.default": "Nouvelle section",
  "section.quickNotes": "Notes rapides",
  "export": "Exporter…",
  "import": "Importer…",
  "export.done": "Exportation terminée",
  "import.done": "Importation terminée",
  "backup.filter": "Sauvegarde des notes",
  "backup.filename": "sauvegarde-notes.json",
  "list.pages": "Pages",
  "list.notes": "Notes",
  "list.search": "Recherche : {query}",
  "list.noResults": "Aucun résultat",
  "list.noPages": "Aucune page",
  "list.trashEmpty": "La corbeille est vide",
  "trash.empty": "Vider la corbeille",
  "trash.confirm": "Supprimer définitivement toutes les pages de la corbeille ?",
  "trash.confirmButton": "Tout supprimer",
  "page.new": "Nouvelle page",
  "page.newShortcut": "Nouvelle page (Ctrl+N)",
  "page.pin": "Épingler",
  "page.unpin": "Détacher",
  "page.pinTitle": "Épingler la page",
  "page.duplicate": "Dupliquer",
  "page.moveTo": "Déplacer vers {target}",
  "page.restore": "Restaurer",
  "page.deletePermanently": "Supprimer définitivement",
  "page.more": "Plus",
  "action.rename": "Renommer…",
  "action.delete": "Supprimer",
  "action.cancel": "Annuler",
  "action.ok": "OK",
  "action.back": "Retour",
  "confirm.deleteWithPages": "Supprimer « {title} » et toutes ses pages ?",
  "editor.label": "Éditeur",
  "editor.empty": "Sélectionnez ou créez une page.",
  "editor.titlePlaceholder": "Titre",
  "editor.titleLabel": "Titre de la page",
  "editor.contentLabel": "Contenu de la page",
  "tag.add": "+ étiquette",
  "tag.remove": "Retirer l’étiquette",
  "toolbar.bold": "Gras (Ctrl+B)",
  "toolbar.italic": "Italique (Ctrl+I)",
  "toolbar.underline": "Souligné (Ctrl+U)",
  "toolbar.strike": "Barré",
  "toolbar.style": "Style de paragraphe",
  "toolbar.bullets": "Liste à puces",
  "toolbar.numbers": "Liste numérotée",
  "toolbar.checklist": "Liste de contrôle (Ctrl+Maj+L)",
  "toolbar.highlight": "Surligner",
  "toolbar.table": "Insérer un tableau",
  "toolbar.link": "Insérer un lien",
  "toolbar.linkPrompt": "Adresse du lien",
  "style.body": "Corps",
  "style.title": "Titre",
  "style.heading": "En-tête",
  "style.subheading": "Sous-titre",
  "style.mono": "Chasse fixe",
  "style.quote": "Citation",
  "color.yellow": "Jaune",
  "color.green": "Vert",
  "color.blue": "Bleu",
  "color.pink": "Rose",
  "color.orange": "Orange",
};

const nl: Dictionary = {
  "menu.label": "Menu",
  "settings.title": "Instellingen",
  "settings.open": "Instellingen…",
  "settings.language": "Taal",
  "settings.languageSystem": "Systeemtaal ({name})",
  "about.title": "Over",
  "about.text": "AUTEVICO Bureau Notities {version}\nGelicentieerd onder de GNU General Public License, versie 3 of later.",
  "suite": "AUTEVICO Bureau",
  "app.name": "Notities",
  "search.placeholder": "Zoeken in alle notities",
  "search.label": "Zoeken",
  "nav.notebooks": "Notitieblokken",
  "nav.tags": "Tags",
  "nav.allNotes": "Alle notities",
  "nav.recentlyDeleted": "Recent verwijderd",
  "notebook.new": "Nieuw notitieblok",
  "notebook.rename": "Notitieblok hernoemen",
  "notebook.delete": "Notitieblok verwijderen…",
  "notebook.default": "Mijn notitieblok",
  "section.new": "Nieuwe sectie",
  "section.add": "+ Sectie",
  "section.rename": "Sectie hernoemen",
  "section.delete": "Sectie verwijderen…",
  "section.default": "Nieuwe sectie",
  "section.quickNotes": "Snelle notities",
  "export": "Exporteren…",
  "import": "Importeren…",
  "export.done": "Export voltooid",
  "import.done": "Import voltooid",
  "backup.filter": "Notitiesback-up",
  "backup.filename": "notities-backup.json",
  "list.pages": "Pagina’s",
  "list.notes": "Notities",
  "list.search": "Zoeken: {query}",
  "list.noResults": "Geen resultaten",
  "list.noPages": "Geen pagina’s",
  "list.trashEmpty": "De prullenbak is leeg",
  "trash.empty": "Prullenbak legen",
  "trash.confirm": "Alle pagina’s in de prullenbak definitief verwijderen?",
  "trash.confirmButton": "Alles verwijderen",
  "page.new": "Nieuwe pagina",
  "page.newShortcut": "Nieuwe pagina (Ctrl+N)",
  "page.pin": "Vastmaken",
  "page.unpin": "Losmaken",
  "page.pinTitle": "Pagina vastmaken",
  "page.duplicate": "Dupliceren",
  "page.moveTo": "Verplaatsen naar {target}",
  "page.restore": "Herstellen",
  "page.deletePermanently": "Definitief verwijderen",
  "page.more": "Meer",
  "action.rename": "Hernoemen…",
  "action.delete": "Verwijderen",
  "action.cancel": "Annuleren",
  "action.ok": "OK",
  "action.back": "Terug",
  "confirm.deleteWithPages": "‘{title}’ en alle pagina’s verwijderen?",
  "editor.label": "Editor",
  "editor.empty": "Selecteer of maak een pagina.",
  "editor.titlePlaceholder": "Titel",
  "editor.titleLabel": "Paginatitel",
  "editor.contentLabel": "Pagina-inhoud",
  "tag.add": "+ tag",
  "tag.remove": "Tag verwijderen",
  "toolbar.bold": "Vet (Ctrl+B)",
  "toolbar.italic": "Cursief (Ctrl+I)",
  "toolbar.underline": "Onderstrepen (Ctrl+U)",
  "toolbar.strike": "Doorhalen",
  "toolbar.style": "Alinea-opmaak",
  "toolbar.bullets": "Lijst met opsommingstekens",
  "toolbar.numbers": "Genummerde lijst",
  "toolbar.checklist": "Checklist (Ctrl+Shift+L)",
  "toolbar.highlight": "Markeren",
  "toolbar.table": "Tabel invoegen",
  "toolbar.link": "Link invoegen",
  "toolbar.linkPrompt": "Linkadres",
  "style.body": "Tekst",
  "style.title": "Titel",
  "style.heading": "Kop",
  "style.subheading": "Subkop",
  "style.mono": "Vaste breedte",
  "style.quote": "Citaat",
  "color.yellow": "Geel",
  "color.green": "Groen",
  "color.blue": "Blauw",
  "color.pink": "Roze",
  "color.orange": "Oranje",
};

/** All available dictionaries, by ISO 639-1 language code. */
const dictionaries = { en, de, fr, nl } as const;
export type Language = keyof typeof dictionaries;

/** Language codes with a translation, in display order. */
export const languages = Object.keys(dictionaries) as Language[];

/** Names of the languages, each written in the language itself. */
export const languageNames: Record<Language, string> = {
  en: "English", de: "Deutsch", fr: "Français", nl: "Nederlands",
};

/**
 * Best guess from the web view, used only until the backend has answered
 * (and in a plain browser during development). The backend decides the
 * real language with notes_core::i18n::resolve_language, which also takes
 * the user's manual choice into account.
 */
function detectLanguage(): Language {
  const prefs = navigator.languages?.length ? navigator.languages : [navigator.language];
  for (const tag of prefs) {
    const code = tag.toLowerCase().split("-")[0];
    if (code in dictionaries) return code as Language;
  }
  return "en";
}

let current: Language = detectLanguage();
let dict: Dictionary = dictionaries[current];

/** The language currently in use. */
export function language(): Language {
  return current;
}

/** Switches the language; unknown codes fall back to English. */
export function setLanguage(code: string): void {
  current = code in dictionaries ? (code as Language) : "en";
  dict = dictionaries[current];
}

/**
 * Returns the translation of `key`, with `{name}` placeholders replaced by
 * `params.name`. The result is plain text and must be inserted with
 * textContent (never innerHTML), like all other UI strings.
 */
export function t(key: Key, params: Record<string, string> = {}): string {
  return dict[key].replace(/\{(\w+)\}/g, (m, name: string) => params[name] ?? m);
}

/** Applies the language attributes and translates the static HTML. */
export function applyTranslations(root: ParentNode = document): void {
  document.documentElement.lang = current;
  const fill = (attr: string, apply: (el: HTMLElement, text: string) => void) => {
    for (const el of root.querySelectorAll<HTMLElement>(`[${attr}]`)) {
      apply(el, t(el.getAttribute(attr) as Key));
    }
  };
  fill("data-i18n", (el, s) => (el.textContent = s));
  fill("data-i18n-placeholder", (el, s) => el.setAttribute("placeholder", s));
  fill("data-i18n-title", (el, s) => (el.title = s));
  fill("data-i18n-aria", (el, s) => el.setAttribute("aria-label", s));
}
