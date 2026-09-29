use std::ops::Range;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{Style, SyntaxHighlighter};

static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?P<COMMENT>/\*(?s:.*?)\*/)|(?P<STRING>"([^"\\]|\\.)*"|'([^'\\]|\\.)*')|(?P<HEXCOLOR>#[0-9a-fA-F]{3,8}\b)|(?P<ATRULE>@[a-zA-Z-]+)|(?P<PROPERTY>[a-zA-Z-]+(?=[ \t]*:))|(?P<NUMBER>-?\d+(\.\d+)?(px|em|rem|%|vh|vw|pt|s|ms|deg)?)|(?P<PUNCTUATION>[{};:,])"#,
    )
    .expect("valid css regex")
});

/// Подсветка CSS: комментарии, строки, hex-цвета, @-правила, свойства, числа.
pub struct CssSyntaxHighlighter;

impl SyntaxHighlighter for CssSyntaxHighlighter {
    fn compute_highlighting(&self, text: &str) -> Vec<(Range<usize>, Style)> {
        let mut spans = Vec::new();
        for caps in PATTERN.captures_iter(text) {
            let Ok(caps) = caps else { continue };
            let m = caps.get(0).unwrap();
            let style = if caps.name("COMMENT").is_some() {
                Style::Comment
            } else if caps.name("STRING").is_some() {
                Style::String_
            } else if caps.name("HEXCOLOR").is_some() {
                Style::HexColor
            } else if caps.name("ATRULE").is_some() {
                Style::AtRule
            } else if caps.name("PROPERTY").is_some() {
                Style::Property
            } else if caps.name("NUMBER").is_some() {
                Style::Number
            } else if caps.name("PUNCTUATION").is_some() {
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
    fn highlights_property_hex_color_and_at_rule() {
        let text = "@media screen { color: #fff; width: 10px; }";
        let spans = CssSyntaxHighlighter.compute_highlighting(text);
        let has = |style: Style, needle: &str| {
            spans.iter().any(|(r, s)| *s == style && &text[r.clone()] == needle)
        };
        assert!(has(Style::AtRule, "@media"));
        assert!(has(Style::Property, "color"));
        assert!(has(Style::HexColor, "#fff"));
        assert!(has(Style::Property, "width"));
        assert!(has(Style::Number, "10px"));
    }

    #[test]
    fn block_comment_is_non_greedy_across_declarations() {
        let text = "/* a */ .x { /* b */ }";
        let spans = CssSyntaxHighlighter.compute_highlighting(text);
        let comments: Vec<&str> = spans
            .iter()
            .filter(|(_, s)| *s == Style::Comment)
            .map(|(r, _)| &text[r.clone()])
            .collect();
        assert_eq!(comments, vec!["/* a */", "/* b */"]);
    }
}
