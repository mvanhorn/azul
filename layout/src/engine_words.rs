//! The words of the engine's OWN widgets: what a window control tells assistive technology.
//!
//! A widget of the engine cannot ask the app for its words: an app may register no Fluent resources at all,
//! and a screen reader that reads the key itself ("azul-csd-close") is worse than one that reads English. So
//! the widget declares a KEY (`AzString::tr`), and the window says it with the app's own message when the app's
//! resources have one (an app that wants other words, or a language this table does not speak, defines the same
//! id: its message wins), and with the word of this table otherwise: English, or German for a `de` language.
//! The accessibility tree and the element list of the phones read every string a node declares through
//! [`engine_word`] ([`crate::window::LayoutWindow::update_a11y_tree`]).

/// `(key, English, German)`: every word of the engine's widgets. The keys carry the `azul-` prefix that an app's
/// own keys do not.
static ENGINE_WORDS: &[(&str, &str, &str)] = &[
    ("azul-csd-close", "Close", "Schlie\u{00DF}en"),
    ("azul-csd-minimize", "Minimize", "Minimieren"),
    // the button's name does not know the window's frame (the glyph does, in its own view): both actions in one
    ("azul-csd-maximize-restore", "Maximize or restore", "Maximieren oder Wiederherstellen"),
    ("azul-csd-maximize", "Maximize", "Maximieren"),
    ("azul-csd-restore", "Restore", "Wiederherstellen"),
];

/// The engine's word for `key` in `language` (a BCP 47 tag: `de-DE`): German for a `de` language, English for
/// every other one; `None` for a key the engine has no word for (an app's own key).
#[must_use]
pub(crate) fn engine_word(key: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = ENGINE_WORDS.iter().find(|(name, _, _)| *name == key)?;
    let primary = language.split(['-', '_']).next().unwrap_or_default();
    Some(if primary.eq_ignore_ascii_case("de") { *german } else { *english })
}

#[cfg(test)]
#[path = "engine_words_test.rs"]
mod engine_words_test;
