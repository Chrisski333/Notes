// SPDX-License-Identifier: GPL-3.0-or-later

//! Language selection.
//!
//! The application is translated into a fixed set of languages
//! ([`SUPPORTED_LANGUAGES`]). The user preference is stored in the settings
//! table under [`LANGUAGE_SETTING`] and is either one of these language codes
//! or [`SYSTEM_LANGUAGE`], meaning "follow the operating system".
//!
//! [`resolve_language`] turns preference and system locale into the language
//! that is actually used. Both the native menu (Rust) and the web interface
//! use this single function, so they can never disagree.

/// Languages with a complete translation (ISO 639-1 codes). English first:
/// it is the fallback.
pub const SUPPORTED_LANGUAGES: &[&str] = &["en", "de", "fr", "nl", "it", "es", "pt"];

/// Settings key under which the language preference is stored.
pub const LANGUAGE_SETTING: &str = "language";

/// Preference value meaning "use the language of the operating system".
pub const SYSTEM_LANGUAGE: &str = "system";

/// Extracts a supported language code from a locale such as `de-AT`,
/// `fr_CH.UTF-8` or `nl`. Returns `None` for unsupported languages.
pub fn supported_language(locale: &str) -> Option<&'static str> {
    let code = locale
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    SUPPORTED_LANGUAGES.iter().copied().find(|l| *l == code)
}

/// Determines the language to use.
///
/// * `preference` - the stored user choice (`None` or `"system"` = follow
///   the system),
/// * `system_locales` - the locales of the operating system in order of
///   preference (the first supported one wins).
///
/// Falls back to English when nothing matches.
pub fn resolve_language<'a>(
    preference: Option<&str>,
    system_locales: impl IntoIterator<Item = &'a str>,
) -> &'static str {
    if let Some(lang) = preference.and_then(supported_language) {
        return lang;
    }
    system_locales
        .into_iter()
        .find_map(supported_language)
        .unwrap_or(SUPPORTED_LANGUAGES[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_preference_wins() {
        assert_eq!(resolve_language(Some("fr"), ["de-DE"]), "fr");
    }

    #[test]
    fn system_language_is_used() {
        assert_eq!(resolve_language(Some("system"), ["de_AT.UTF-8"]), "de");
        assert_eq!(resolve_language(None, ["nl-BE"]), "nl");
        // The first *supported* system language is taken.
        assert_eq!(resolve_language(None, ["ja-JP", "fr-CA"]), "fr");
    }

    #[test]
    fn falls_back_to_english() {
        assert_eq!(resolve_language(None, ["ja-JP"]), "en");
        assert_eq!(resolve_language(None, ["pt-BR"]), "pt");
        assert_eq!(resolve_language(None, ["es_MX.UTF-8"]), "es");
        assert_eq!(resolve_language(None, ["it-CH"]), "it");
        assert_eq!(resolve_language(Some("xx"), []), "en");
    }
}
