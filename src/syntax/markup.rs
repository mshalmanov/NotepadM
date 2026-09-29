use std::ops::Range;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{Style, SyntaxHighlighter};

// Группы (по порядку открывающих скобок): 1=ELEMENT, 2=открывающая скобка,
// 3=имя тега, 4=атрибуты, 5=закрывающая скобка, 6=COMMENT, 7=DOCTYPE.
static TAG_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?P<ELEMENT>(</?[ \t]*)([\w:.-]+)([^<>]*)([ \t]*/?>))|(?P<COMMENT><!--[^<>]*-->)|(?P<DOCTYPE><!(?i:DOCTYPE)[^<>]*>)",
    )
    .expect("valid markup tag regex")
});

static ATTRIBUTES_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"([\w:-]+)([ \t]*=[ \t]*)("[^"]*"|'[^']*')"#).expect("valid attributes regex")
});

const GROUP_OPEN_BRACKET: usize = 2;
const GROUP_ELEMENT_NAME: usize = 3;
const GROUP_ATTRIBUTES_SECTION: usize = 4;
const GROUP_CLOSE_BRACKET: usize = 5;

const ATTR_GROUP_NAME: usize = 1;
const ATTR_GROUP_EQUALS: usize = 2;
const ATTR_GROUP_VALUE: usize = 3;

/// Подсветка тегов/атрибутов для HTML и XML.
pub struct MarkupSyntaxHighlighter;

impl SyntaxHighlighter for MarkupSyntaxHighlighter {
    fn compute_highlighting(&self, text: &str) -> Vec<(Range<usize>, Style)> {
        let mut spans = Vec::new();

        for caps in TAG_PATTERN.captures_iter(text) {
            let Ok(caps) = caps else { continue };

            if caps.name("COMMENT").is_some() || caps.name("DOCTYPE").is_some() {
                let m = caps.get(0).unwrap();
                spans.push((m.start()..m.end(), Style::Comment));
                continue;
            }

            if caps.name("ELEMENT").is_none() {
                continue;
            }

            let open_bracket = caps.get(GROUP_OPEN_BRACKET).unwrap();
            let element_name = caps.get(GROUP_ELEMENT_NAME).unwrap();
            let attributes = caps.get(GROUP_ATTRIBUTES_SECTION).unwrap();
            let close_bracket = caps.get(GROUP_CLOSE_BRACKET).unwrap();

            spans.push((open_bracket.start()..open_bracket.end(), Style::TagMark));
            spans.push((element_name.start()..element_name.end(), Style::AnyTag));

            if !attributes.as_str().is_empty() {
                for attr_caps in ATTRIBUTES_PATTERN.captures_iter(attributes.as_str()) {
                    let Ok(attr_caps) = attr_caps else { continue };
                    let name = attr_caps.get(ATTR_GROUP_NAME).unwrap();
                    let equals = attr_caps.get(ATTR_GROUP_EQUALS).unwrap();
                    let value = attr_caps.get(ATTR_GROUP_VALUE).unwrap();
                    let base = attributes.start();
                    spans.push((base + name.start()..base + name.end(), Style::Attribute));
                    spans.push((base + equals.start()..base + equals.end(), Style::TagMark));
                    spans.push((base + value.start()..base + value.end(), Style::AValue));
                }
            }

            spans.push((close_bracket.start()..close_bracket.end(), Style::TagMark));
        }

        spans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_tag_name_attribute_and_value() {
        let text = r#"<div id="main" class='a'>text</div>"#;
        let spans = MarkupSyntaxHighlighter.compute_highlighting(text);
        let has = |style: Style, needle: &str| {
            spans.iter().any(|(r, s)| *s == style && &text[r.clone()] == needle)
        };
        assert!(has(Style::AnyTag, "div"));
        assert!(has(Style::Attribute, "id"));
        assert!(has(Style::AValue, "\"main\""));
        assert!(has(Style::Attribute, "class"));
        assert!(has(Style::AValue, "'a'"));
        assert!(has(Style::TagMark, "</"));
    }

    #[test]
    fn comment_is_highlighted_as_a_single_span() {
        let text = "<!-- a comment --><p>x</p>";
        let spans = MarkupSyntaxHighlighter.compute_highlighting(text);
        assert!(spans.iter().any(|(r, s)| *s == Style::Comment && &text[r.clone()] == "<!-- a comment -->"));
    }
}
