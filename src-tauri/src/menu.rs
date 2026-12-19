// SPDX-License-Identifier: GPL-3.0-or-later

//! Native, localised application menu for the desktop platforms.
//!
//! The menu follows the conventions of each operating system:
//!
//! * **macOS** (Human Interface Guidelines): an application menu named after
//!   the app with About, Check for Updates…, Settings… (⌘,), Services, Hide/Show and Quit; then
//!   File, Edit, Format, View, Window. Window and Help menus are expected by
//!   macOS; system items such as "Enter Full Screen" are added by macOS itself.
//!   macOS has no keyboard mnemonics, so the `&` markers are removed.
//! * **Windows 11**: a menu bar in the window with access keys (Alt+letter,
//!   written as `&` in the texts): File (… Exit, Alt+F4), Edit, Format, View,
//!   Tools (Options…), Help (Check for Updates…, About).
//! * **Linux** (GNOME / KDE): a menu bar with mnemonics: File (… Quit,
//!   Ctrl+Q), Edit (… Preferences), Format, View, Help (Check for Updates…,
//!   About).
//!
//! Android and iOS/iPadOS have no menu bar. There the web interface shows an
//! in-app menu button with the same commands (see `ui/src/main.ts`).
//!
//! Most items do not act in Rust; they send their id to the web interface
//! as a `menu-action` event, where the matching action runs. Clipboard and
//! undo items are native ("predefined") items, so they behave exactly like
//! in every other application of the system.

use tauri::menu::{
    AboutMetadata, CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu, SubmenuBuilder,
};
use tauri::{AppHandle, Runtime};

/// Translated menu texts. `&` marks the access key on Windows and Linux.
pub struct Texts {
    file: &'static str,
    edit: &'static str,
    format: &'static str,
    view: &'static str,
    window: &'static str,
    tools: &'static str,
    help: &'static str,
    about: &'static str,
    settings_macos: &'static str,
    options_windows: &'static str,
    preferences_linux: &'static str,
    services: &'static str,
    hide: &'static str,
    hide_others: &'static str,
    show_all: &'static str,
    quit_macos: &'static str,
    exit_windows: &'static str,
    quit_linux: &'static str,
    new_page: &'static str,
    new_section: &'static str,
    new_notebook: &'static str,
    import: &'static str,
    export: &'static str,
    close_window: &'static str,
    undo: &'static str,
    redo: &'static str,
    cut: &'static str,
    copy: &'static str,
    paste: &'static str,
    select_all: &'static str,
    find: &'static str,
    bold: &'static str,
    italic: &'static str,
    underline: &'static str,
    strike: &'static str,
    bullets: &'static str,
    numbers: &'static str,
    checklist: &'static str,
    language: &'static str,
    language_system: &'static str,
    minimize: &'static str,
    zoom: &'static str,
    about_comments: &'static str,
    check_updates: &'static str,
}

const EN: Texts = Texts {
    file: "&File",
    edit: "&Edit",
    format: "F&ormat",
    view: "&View",
    window: "Window",
    tools: "&Tools",
    help: "&Help",
    about: "&About AUTEVICO Bureau Notes",
    settings_macos: "Settings…",
    options_windows: "&Options…",
    preferences_linux: "Pr&eferences",
    services: "Services",
    hide: "Hide AUTEVICO Bureau Notes",
    hide_others: "Hide Others",
    show_all: "Show All",
    quit_macos: "Quit AUTEVICO Bureau Notes",
    exit_windows: "E&xit",
    quit_linux: "&Quit",
    new_page: "&New Page",
    new_section: "New &Section",
    new_notebook: "New Note&book",
    import: "&Import…",
    export: "&Export…",
    close_window: "&Close Window",
    undo: "&Undo",
    redo: "&Redo",
    cut: "Cu&t",
    copy: "&Copy",
    paste: "&Paste",
    select_all: "Select &All",
    find: "&Find…",
    bold: "&Bold",
    italic: "&Italic",
    underline: "&Underline",
    strike: "&Strikethrough",
    bullets: "Bulleted &List",
    numbers: "&Numbered List",
    checklist: "&Checklist",
    language: "&Language",
    language_system: "&System Language",
    minimize: "Minimize",
    zoom: "Zoom",
    about_comments: "Notes of the AUTEVICO Bureau office suite",
    check_updates: "Check for &Updates…",
};

const DE: Texts = Texts {
    file: "&Datei",
    edit: "&Bearbeiten",
    format: "F&ormat",
    view: "&Ansicht",
    window: "Fenster",
    tools: "E&xtras",
    help: "&Hilfe",
    about: "Ü&ber AUTEVICO Bureau Notes",
    settings_macos: "Einstellungen …",
    options_windows: "&Optionen …",
    preferences_linux: "&Einstellungen",
    services: "Dienste",
    hide: "AUTEVICO Bureau Notes ausblenden",
    hide_others: "Andere ausblenden",
    show_all: "Alle einblenden",
    quit_macos: "AUTEVICO Bureau Notes beenden",
    exit_windows: "&Beenden",
    quit_linux: "&Beenden",
    new_page: "&Neue Seite",
    new_section: "Neuer &Abschnitt",
    new_notebook: "Neues Noti&zbuch",
    import: "&Importieren …",
    export: "&Exportieren …",
    close_window: "Fenster &schließen",
    undo: "&Rückgängig",
    redo: "&Wiederholen",
    cut: "&Ausschneiden",
    copy: "&Kopieren",
    paste: "E&infügen",
    select_all: "Alles a&uswählen",
    find: "&Suchen …",
    bold: "&Fett",
    italic: "&Kursiv",
    underline: "&Unterstrichen",
    strike: "&Durchgestrichen",
    bullets: "&Aufzählung",
    numbers: "&Nummerierte Liste",
    checklist: "&Checkliste",
    language: "&Sprache",
    language_system: "S&ystemsprache",
    minimize: "Im Dock ablegen",
    zoom: "Zoomen",
    about_comments: "Notizen-App der Office-Suite AUTEVICO Bureau",
    check_updates: "Nach &Updates suchen …",
};

const FR: Texts = Texts {
    file: "&Fichier",
    edit: "&Édition",
    format: "F&ormat",
    view: "&Affichage",
    window: "Fenêtre",
    tools: "&Outils",
    help: "Aid&e",
    about: "À &propos d’AUTEVICO Bureau Notes",
    settings_macos: "Réglages…",
    options_windows: "&Options…",
    preferences_linux: "&Préférences",
    services: "Services",
    hide: "Masquer AUTEVICO Bureau Notes",
    hide_others: "Masquer les autres",
    show_all: "Tout afficher",
    quit_macos: "Quitter AUTEVICO Bureau Notes",
    exit_windows: "&Quitter",
    quit_linux: "&Quitter",
    new_page: "&Nouvelle page",
    new_section: "Nouvelle &section",
    new_notebook: "Nouveau &bloc-notes",
    import: "&Importer…",
    export: "&Exporter…",
    close_window: "&Fermer la fenêtre",
    undo: "&Annuler",
    redo: "&Rétablir",
    cut: "Co&uper",
    copy: "&Copier",
    paste: "C&oller",
    select_all: "&Tout sélectionner",
    find: "Rec&hercher…",
    bold: "&Gras",
    italic: "&Italique",
    underline: "&Souligné",
    strike: "&Barré",
    bullets: "Liste à &puces",
    numbers: "Liste &numérotée",
    checklist: "Liste de &contrôle",
    language: "&Langue",
    language_system: "Langue du &système",
    minimize: "Placer dans le Dock",
    zoom: "Réduire/agrandir",
    about_comments: "Notes de la suite bureautique AUTEVICO Bureau",
    check_updates: "Rechercher des &mises à jour…",
};

const NL: Texts = Texts {
    file: "&Bestand",
    edit: "Be&werken",
    format: "&Opmaak",
    view: "Beel&d",
    window: "Venster",
    tools: "E&xtra",
    help: "&Help",
    about: "&Over AUTEVICO Bureau Notes",
    settings_macos: "Instellingen…",
    options_windows: "&Opties…",
    preferences_linux: "&Voorkeuren",
    services: "Voorzieningen",
    hide: "Verberg AUTEVICO Bureau Notes",
    hide_others: "Verberg andere",
    show_all: "Toon alles",
    quit_macos: "Stop AUTEVICO Bureau Notes",
    exit_windows: "&Afsluiten",
    quit_linux: "&Afsluiten",
    new_page: "&Nieuwe pagina",
    new_section: "Nieuwe &sectie",
    new_notebook: "Nieuw &notitieblok",
    import: "&Importeren…",
    export: "&Exporteren…",
    close_window: "Venster &sluiten",
    undo: "&Ongedaan maken",
    redo: "Opnieuw &uitvoeren",
    cut: "K&nippen",
    copy: "&Kopiëren",
    paste: "&Plakken",
    select_all: "&Alles selecteren",
    find: "&Zoeken…",
    bold: "&Vet",
    italic: "&Cursief",
    underline: "&Onderstrepen",
    strike: "&Doorhalen",
    bullets: "Lijst met &opsommingstekens",
    numbers: "&Genummerde lijst",
    checklist: "&Checklist",
    language: "&Taal",
    language_system: "&Systeemtaal",
    minimize: "Minimaliseer",
    zoom: "Zoom",
    about_comments: "Notitie-app van de kantoorsuite AUTEVICO Bureau",
    check_updates: "Controleren op &updates…",
};

const IT: Texts = Texts {
    file: "&File",
    edit: "&Modifica",
    format: "F&ormato",
    view: "&Vista",
    window: "Finestra",
    tools: "S&trumenti",
    help: "&Aiuto",
    about: "&Informazioni su AUTEVICO Bureau Notes",
    settings_macos: "Impostazioni…",
    options_windows: "&Opzioni…",
    preferences_linux: "&Preferenze",
    services: "Servizi",
    hide: "Nascondi AUTEVICO Bureau Notes",
    hide_others: "Nascondi altre",
    show_all: "Mostra tutte",
    quit_macos: "Esci da AUTEVICO Bureau Notes",
    exit_windows: "&Esci",
    quit_linux: "&Esci",
    new_page: "&Nuova pagina",
    new_section: "Nuova &sezione",
    new_notebook: "Nuovo &blocco appunti",
    import: "&Importa…",
    export: "E&sporta…",
    close_window: "&Chiudi finestra",
    undo: "&Annulla",
    redo: "&Ripeti",
    cut: "&Taglia",
    copy: "&Copia",
    paste: "&Incolla",
    select_all: "Seleziona t&utto",
    find: "Tro&va…",
    bold: "&Grassetto",
    italic: "&Corsivo",
    underline: "&Sottolineato",
    strike: "&Barrato",
    bullets: "Elenco &puntato",
    numbers: "Elenco &numerato",
    checklist: "&Lista di controllo",
    language: "&Lingua",
    language_system: "Lingua di &sistema",
    minimize: "Contrai",
    zoom: "Ridimensiona",
    about_comments: "App per appunti della suite per l’ufficio AUTEVICO Bureau",
    check_updates: "Verifica &aggiornamenti…",
};

const ES: Texts = Texts {
    file: "&Archivo",
    edit: "&Edición",
    format: "F&ormato",
    view: "&Ver",
    window: "Ventana",
    tools: "&Herramientas",
    help: "Ay&uda",
    about: "&Acerca de AUTEVICO Bureau Notes",
    settings_macos: "Ajustes…",
    options_windows: "&Opciones…",
    preferences_linux: "&Preferencias",
    services: "Servicios",
    hide: "Ocultar AUTEVICO Bureau Notes",
    hide_others: "Ocultar otros",
    show_all: "Mostrar todo",
    quit_macos: "Salir de AUTEVICO Bureau Notes",
    exit_windows: "&Salir",
    quit_linux: "&Salir",
    new_page: "&Nueva página",
    new_section: "Nueva &sección",
    new_notebook: "Nuevo &bloc de notas",
    import: "&Importar…",
    export: "&Exportar…",
    close_window: "&Cerrar ventana",
    undo: "&Deshacer",
    redo: "&Rehacer",
    cut: "Cor&tar",
    copy: "&Copiar",
    paste: "&Pegar",
    select_all: "Seleccionar t&odo",
    find: "&Buscar…",
    bold: "&Negrita",
    italic: "&Cursiva",
    underline: "&Subrayado",
    strike: "&Tachado",
    bullets: "Lista con &viñetas",
    numbers: "Lista &numerada",
    checklist: "Lista de co&mprobación",
    language: "&Idioma",
    language_system: "Idioma del &sistema",
    minimize: "Minimizar",
    zoom: "Zoom",
    about_comments: "Aplicación de notas de la suite ofimática AUTEVICO Bureau",
    check_updates: "Buscar &actualizaciones…",
};

const PT: Texts = Texts {
    file: "&Ficheiro",
    edit: "&Editar",
    format: "F&ormatar",
    view: "&Ver",
    window: "Janela",
    tools: "&Ferramentas",
    help: "Aj&uda",
    about: "&Acerca do AUTEVICO Bureau Notes",
    settings_macos: "Definições…",
    options_windows: "&Opções…",
    preferences_linux: "&Preferências",
    services: "Serviços",
    hide: "Ocultar AUTEVICO Bureau Notes",
    hide_others: "Ocultar outros",
    show_all: "Mostrar tudo",
    quit_macos: "Sair do AUTEVICO Bureau Notes",
    exit_windows: "&Sair",
    quit_linux: "&Sair",
    new_page: "&Nova página",
    new_section: "Nova &secção",
    new_notebook: "Novo &bloco de notas",
    import: "&Importar…",
    export: "&Exportar…",
    close_window: "Fe&char janela",
    undo: "&Anular",
    redo: "&Refazer",
    cut: "Cor&tar",
    copy: "&Copiar",
    paste: "Co&lar",
    select_all: "Selecionar &tudo",
    find: "&Procurar…",
    bold: "&Negrito",
    italic: "&Itálico",
    underline: "&Sublinhado",
    strike: "&Rasurado",
    bullets: "Lista com &marcas",
    numbers: "Lista n&umerada",
    checklist: "Lista de &verificação",
    language: "&Idioma",
    language_system: "Idioma do &sistema",
    minimize: "Minimizar",
    zoom: "Zoom",
    about_comments: "Aplicação de notas da suite de escritório AUTEVICO Bureau",
    check_updates: "Procurar &atualizações…",
};

/// Returns the texts of a supported language code (English by default).
pub fn texts(language: &str) -> &'static Texts {
    match language {
        "de" => &DE,
        "fr" => &FR,
        "nl" => &NL,
        "it" => &IT,
        "es" => &ES,
        "pt" => &PT,
        _ => &EN,
    }
}

/// Names of the languages, always written in the language itself so users
/// can find their language even when the interface is in another one.
const LANGUAGE_NAMES: &[(&str, &str)] =
    &[
    ("en", "English"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("nl", "Nederlands"),
    ("it", "Italiano"),
    ("es", "Español"),
    ("pt", "Português"),
];

/// Removes the `&` access-key markers on macOS, which has no mnemonics.
fn label(text: &str) -> String {
    if cfg!(target_os = "macos") { text.replace('&', "") } else { text.to_string() }
}

/// Short-hand for a custom menu item whose id is sent to the web interface.
fn item<R: Runtime>(app: &AppHandle<R>, id: &str, text: &str, accel: Option<&str>) -> tauri::Result<MenuItem<R>> {
    MenuItem::with_id(app, id, label(text), true, accel)
}

/// Builds the complete menu for `language` (the language in use) and
/// `preference` (the stored choice, `"system"` or a code, to check the
/// matching entry of the language submenu).
pub fn build<R: Runtime>(app: &AppHandle<R>, language: &str, preference: &str) -> tauri::Result<Menu<R>> {
    let t = texts(language);
    let version = app.package_info().version.to_string();
    let about = AboutMetadata {
        name: Some("AUTEVICO Bureau Notes".into()),
        version: Some(version),
        comments: Some(t.about_comments.into()),
        copyright: Some("© AUTEVICO Bureau contributors".into()),
        license: Some("GPL-3.0-or-later".into()),
        ..Default::default()
    };

    // --- File ---------------------------------------------------------
    let mut file = SubmenuBuilder::new(app, label(t.file))
        .item(&item(app, "new-page", t.new_page, Some("CmdOrCtrl+N"))?)
        .item(&item(app, "new-section", t.new_section, Some("CmdOrCtrl+Shift+N"))?)
        .item(&item(app, "new-notebook", t.new_notebook, Some("CmdOrCtrl+Alt+N"))?)
        .separator()
        .item(&item(app, "import", t.import, None)?)
        .item(&item(app, "export", t.export, None)?)
        .separator();
    if cfg!(target_os = "macos") {
        file = file.close_window_with_text(label(t.close_window));
    } else if cfg!(target_os = "windows") {
        file = file.item(&item(app, "quit", t.exit_windows, Some("Alt+F4"))?);
    } else {
        // GTK has no predefined Quit / Close items: custom items, handled in
        // `handle_event` below.
        file = file
            .item(&item(app, "close-window", t.close_window, Some("Ctrl+W"))?)
            .item(&item(app, "quit", t.quit_linux, Some("Ctrl+Q"))?);
    }

    // --- Edit ---------------------------------------------------------
    let mut edit = SubmenuBuilder::new(app, label(t.edit))
        .undo_with_text(label(t.undo))
        .redo_with_text(label(t.redo))
        .separator()
        .cut_with_text(label(t.cut))
        .copy_with_text(label(t.copy))
        .paste_with_text(label(t.paste))
        .select_all_with_text(label(t.select_all))
        .separator()
        .item(&item(app, "find", t.find, Some("CmdOrCtrl+Shift+F"))?);
    if cfg!(target_os = "linux") {
        // GNOME / KDE convention: Edit > Preferences.
        edit = edit.separator().item(&item(app, "settings", t.preferences_linux, None)?);
    }

    // --- Format -------------------------------------------------------
    let format = SubmenuBuilder::new(app, label(t.format))
        .item(&item(app, "format-bold", t.bold, Some("CmdOrCtrl+B"))?)
        .item(&item(app, "format-italic", t.italic, Some("CmdOrCtrl+I"))?)
        .item(&item(app, "format-underline", t.underline, Some("CmdOrCtrl+U"))?)
        .item(&item(app, "format-strike", t.strike, None)?)
        .separator()
        .item(&item(app, "format-bullets", t.bullets, None)?)
        .item(&item(app, "format-numbers", t.numbers, None)?)
        .item(&item(app, "format-checklist", t.checklist, Some("CmdOrCtrl+Shift+L"))?)
        .build()?;

    // --- View > Language ---------------------------------------------
    let mut lang = SubmenuBuilder::new(app, label(t.language)).item(&CheckMenuItem::with_id(
        app,
        "lang:system",
        label(t.language_system),
        true,
        preference == notes_core::i18n::SYSTEM_LANGUAGE,
        None::<&str>,
    )?);
    lang = lang.separator();
    for (code, name) in LANGUAGE_NAMES {
        lang = lang.item(&CheckMenuItem::with_id(app, format!("lang:{code}"), *name, true, preference == *code, None::<&str>)?);
    }
    let view = SubmenuBuilder::new(app, label(t.view)).item(&lang.build()?).build()?;

    // --- Assemble per platform ---------------------------------------
    let menu = Menu::new(app)?;
    if cfg!(target_os = "macos") {
        // The title of the first menu is replaced by the app name by macOS.
        let app_menu = SubmenuBuilder::new(app, "AUTEVICO Bureau Notes")
            .about_with_text(label(t.about), Some(about))
            .item(&item(app, "check-updates", t.check_updates, None)?)
            .separator()
            .item(&item(app, "settings", t.settings_macos, Some("Cmd+,"))?)
            .separator()
            .services_with_text(t.services)
            .separator()
            .hide_with_text(t.hide)
            .hide_others_with_text(t.hide_others)
            .show_all_with_text(t.show_all)
            .separator()
            .quit_with_text(t.quit_macos)
            .build()?;
        let window: Submenu<R> = SubmenuBuilder::new(app, t.window)
            .minimize_with_text(t.minimize)
            .maximize_with_text(t.zoom)
            .build()?;
        menu.append_items(&[&app_menu, &file.build()?, &edit.build()?, &format, &view, &window])?;
    } else {
        let mut help = SubmenuBuilder::new(app, label(t.help));
        if cfg!(target_os = "windows") {
            let tools = SubmenuBuilder::new(app, label(t.tools))
                .item(&item(app, "settings", t.options_windows, None)?)
                .build()?;
            help = help
                .item(&item(app, "check-updates", t.check_updates, None)?)
                .separator()
                .item(&PredefinedMenuItem::about(app, Some(&label(t.about)), Some(about))?);
            menu.append_items(&[&file.build()?, &edit.build()?, &format, &view, &tools, &help.build()?])?;
        } else {
            help = help
                .item(&item(app, "check-updates", t.check_updates, None)?)
                .separator()
                .item(&PredefinedMenuItem::about(app, Some(&label(t.about)), Some(about))?);
            menu.append_items(&[&file.build()?, &edit.build()?, &format, &view, &help.build()?])?;
        }
    }
    Ok(menu)
}
