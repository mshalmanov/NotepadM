mod css;
mod generic;
mod language_spec;
mod languages;
mod markdown;
mod markup;
mod yaml;

pub use language_spec::LanguageSpec;

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, LazyLock};

/// Класс стиля токена — аналог CSS-классов из syntax-highlighting.css.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Comment,
    String_,
    Keyword,
    Number,
    Punctuation,
    TagMark,
    AnyTag,
    Attribute,
    AValue,
    AtRule,
    Property,
    HexColor,
    MdHeader,
    MdBold,
    MdItalic,
    MdCode,
    MdLink,
    MdBlockquote,
}

/// Аналог `SyntaxHighlighter` (функциональный интерфейс: text -> StyleSpans).
pub trait SyntaxHighlighter: Send + Sync {
    fn compute_highlighting(&self, text: &str) -> Vec<(Range<usize>, Style)>;
}

/// Аналог `SyntaxHighlighters.PLAIN` — пустые StyleSpans на весь текст.
pub struct PlainHighlighter;

impl SyntaxHighlighter for PlainHighlighter {
    fn compute_highlighting(&self, _text: &str) -> Vec<(Range<usize>, Style)> {
        Vec::new()
    }
}

struct Language {
    highlighter: Arc<dyn SyntaxHighlighter>,
    display_name: &'static str,
}

static PLAIN_LANGUAGE: LazyLock<Language> = LazyLock::new(|| Language {
    highlighter: Arc::new(PlainHighlighter),
    display_name: "Plain Text",
});

static LANGUAGES: LazyLock<HashMap<&'static str, Language>> = LazyLock::new(languages::build_map);

fn language_for(file_name: &str) -> &'static Language {
    match file_name.rfind('.') {
        Some(dot) if dot + 1 < file_name.len() => {
            let extension = file_name[dot + 1..].to_lowercase();
            LANGUAGES.get(extension.as_str()).unwrap_or(&PLAIN_LANGUAGE)
        }
        _ => &PLAIN_LANGUAGE,
    }
}

/// Аналог `SyntaxHighlighters.forFileName(String)`.
pub fn for_file_name(file_name: &str) -> Arc<dyn SyntaxHighlighter> {
    Arc::clone(&language_for(file_name).highlighter)
}

/// Аналог `SyntaxHighlighters.nameForFileName(String)`.
pub fn name_for_file_name(file_name: &str) -> &'static str {
    language_for(file_name).display_name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_extensions_resolve_to_expected_display_names() {
        assert_eq!(name_for_file_name("Main.java"), "Java");
        assert_eq!(name_for_file_name("app.py"), "Python");
        assert_eq!(name_for_file_name("main.rs"), "Rust");
        assert_eq!(name_for_file_name("style.css"), "CSS");
        assert_eq!(name_for_file_name("index.html"), "HTML");
        assert_eq!(name_for_file_name("config.yml"), "YAML");
        assert_eq!(name_for_file_name("config.yaml"), "YAML");
        assert_eq!(name_for_file_name("readme.md"), "Markdown");
        assert_eq!(name_for_file_name("script.SH"), "Shell Script", "поиск расширения должен быть регистронезависимым");
    }

    #[test]
    fn unknown_or_missing_extension_falls_back_to_plain_text() {
        assert_eq!(name_for_file_name("New File 1"), "Plain Text");
        assert_eq!(name_for_file_name("no_extension"), "Plain Text");
        assert_eq!(name_for_file_name("trailing.dot."), "Plain Text");
        assert_eq!(name_for_file_name("weird.xyz123"), "Plain Text");
    }

    #[test]
    fn plain_highlighter_returns_no_spans() {
        let spans = for_file_name("New File 1").compute_highlighting("some text with keywords like class");
        assert!(spans.is_empty());
    }
}
