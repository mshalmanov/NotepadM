use std::ops::Range;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{Style, SyntaxHighlighter};

static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)(?m)(?P<COMMENT>#[^\n]*)|(?P<STRING>"([^"\\]|\\.)*"|'([^'\\]|\\.)*')|(?P<KEYWORD>\b(true|false|null|yes|no|on|off)\b)|(?P<NUMBER>-?\d+(\.\d+)?\b)|(?P<KEY>[\w.-]+(?=[ \t]*:([ \t]|$)))|(?P<DASH>^[ \t]*-(?=[ \t]))"#,
    )
    .expect("valid yaml regex")
});

/// Подсветка YAML: комментарии, строки, числа, true/false/null, а также ключи
/// (слово перед двоеточием) — без этого простые файлы вида "key: value"
/// оставались бы почти без подсветки.
pub struct YamlSyntaxHighlighter;

impl SyntaxHighlighter for YamlSyntaxHighlighter {
    fn compute_highlighting(&self, text: &str) -> Vec<(Range<usize>, Style)> {
        let mut spans = Vec::new();
        for caps in PATTERN.captures_iter(text) {
            let Ok(caps) = caps else { continue };
            let m = caps.get(0).unwrap();
            let style = if caps.name("COMMENT").is_some() {
                Style::Comment
            } else if caps.name("STRING").is_some() {
                Style::String_
            } else if caps.name("KEYWORD").is_some() {
                Style::Keyword
            } else if caps.name("NUMBER").is_some() {
                Style::Number
            } else if caps.name("KEY").is_some() {
                Style::Property
            } else if caps.name("DASH").is_some() {
                Style::Punctuation
            } else {
                continue;
            };
            spans.push((m.start()..m.end(), style));
        }
        spans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_key_dash_string_number_and_keyword() {
        let text = "name: \"foo\"\ncount: 3\nactive: true\nitems:\n  - one\n  - two\n# a comment";
        let spans = YamlSyntaxHighlighter.compute_highlighting(text);
        let has = |style: Style, needle: &str| {
            spans.iter().any(|(r, s)| *s == style && &text[r.clone()] == needle)
        };
        assert!(has(Style::Property, "name"));
        assert!(has(Style::String_, "\"foo\""));
        assert!(has(Style::Property, "count"));
        assert!(has(Style::Number, "3"));
        assert!(has(Style::Keyword, "true"));
        assert!(has(Style::Property, "items"));
        assert!(has(Style::Comment, "# a comment"));
        // Тире элемента списка "  - " распознаётся как punctuation
        assert!(spans.iter().any(|(r, s)| *s == Style::Punctuation && text[r.clone()].trim_start().starts_with('-')));
    }
}
