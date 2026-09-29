use std::ops::Range;

use fancy_regex::Regex;

use super::{LanguageSpec, Style, SyntaxHighlighter};

const STRING_PATTERN: &str = r#""([^"\\\n]|\\.)*"|'([^'\\\n]|\\.)*'"#;
const NUMBER_PATTERN: &str = r"-?\d+(\.\d+)?([eE][+-]?\d+)?[fFdDlL]?\b";
const PUNCTUATION_PATTERN: &str = r"[(){}\[\];,:]";

/// Экранирует спецсимволы regex в литеральной строке (аналог `Pattern.quote`).
fn escape_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if "\\^$.|?*+()[]{}".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Регулярочная подсветка для языков с общей структурой токенов: ключевые слова,
/// строки, числа, комментарии, скобки/разделители. Набор ключевых слов и синтаксис
/// комментариев задаётся `LanguageSpec` — так один тип покрывает Java, C-подобные,
/// скриптовые и другие языки без дублирования логики токенизации.
pub struct GenericSyntaxHighlighter {
    regex: Regex,
}

impl GenericSyntaxHighlighter {
    pub fn new(spec: &LanguageSpec) -> Self {
        let keyword_pattern = if spec.keywords.is_empty() {
            "(?!)".to_string() // никогда не совпадает
        } else {
            format!(r"\b({})\b", spec.keywords.join("|"))
        };

        let mut comment_pattern = String::new();
        for line_comment in &spec.line_comments {
            if !comment_pattern.is_empty() {
                comment_pattern.push('|');
            }
            comment_pattern.push_str(&escape_literal(line_comment));
            comment_pattern.push_str("[^\n]*");
        }
        if let (Some(start), Some(end)) = (spec.block_comment_start, spec.block_comment_end) {
            if !comment_pattern.is_empty() {
                comment_pattern.push('|');
            }
            comment_pattern.push_str(&escape_literal(start));
            comment_pattern.push_str("(?s:.*?)");
            comment_pattern.push_str(&escape_literal(end));
        }
        let comment_group = if comment_pattern.is_empty() {
            "(?!)".to_string()
        } else {
            comment_pattern
        };

        let regex_str = format!(
            "(?P<COMMENT>{comment})|(?P<STRING>{string})|(?P<KEYWORD>{keyword})|(?P<NUMBER>{number})|(?P<PUNCTUATION>{punct})",
            comment = comment_group,
            string = STRING_PATTERN,
            keyword = keyword_pattern,
            number = NUMBER_PATTERN,
            punct = PUNCTUATION_PATTERN,
        );

        let final_pattern = if spec.case_insensitive_keywords {
            format!("(?i){regex_str}")
        } else {
            regex_str
        };

        Self {
            regex: Regex::new(&final_pattern).expect("valid generic syntax regex"),
        }
    }
}

impl SyntaxHighlighter for GenericSyntaxHighlighter {
    fn compute_highlighting(&self, text: &str) -> Vec<(Range<usize>, Style)> {
        let mut spans = Vec::new();
        for caps in self.regex.captures_iter(text) {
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

    fn java_spec() -> LanguageSpec {
        LanguageSpec::with_block(vec!["class", "public", "return"], vec!["//"], "/*", "*/")
    }

    #[test]
    fn highlights_keyword_string_number_comment_and_punctuation() {
        let hl = GenericSyntaxHighlighter::new(&java_spec());
        let text = "public class Foo { return 42; } // done \"str\"";
        let spans = hl.compute_highlighting(text);

        let has = |style: Style, needle: &str| {
            spans.iter().any(|(r, s)| *s == style && &text[r.clone()] == needle)
        };
        assert!(has(Style::Keyword, "public"));
        assert!(has(Style::Keyword, "class"));
        assert!(has(Style::Keyword, "return"));
        assert!(has(Style::Number, "42"));
        assert!(has(Style::Punctuation, "{"));
        // строковый литерал внутри комментария не должен подсвечиваться отдельно —
        // весь комментарий одним спаном
        assert!(spans.iter().any(|(r, s)| *s == Style::Comment && text[r.clone()].starts_with("//")));
    }

    #[test]
    fn block_comment_is_non_greedy() {
        let hl = GenericSyntaxHighlighter::new(&java_spec());
        let text = "/* a */ class /* b */";
        let spans = hl.compute_highlighting(text);
        let comments: Vec<&str> = spans
            .iter()
            .filter(|(_, s)| *s == Style::Comment)
            .map(|(r, _)| &text[r.clone()])
            .collect();
        assert_eq!(comments, vec!["/* a */", "/* b */"]);
    }

    #[test]
    fn case_insensitive_keywords_match_any_case() {
        let hl = GenericSyntaxHighlighter::new(&LanguageSpec::new(vec!["select", "from"], vec!["--"]).case_insensitive());
        let text = "SELECT * FROM t";
        let spans = hl.compute_highlighting(text);
        assert!(spans.iter().any(|(r, s)| *s == Style::Keyword && &text[r.clone()] == "SELECT"));
        assert!(spans.iter().any(|(r, s)| *s == Style::Keyword && &text[r.clone()] == "FROM"));
    }

    #[test]
    fn empty_keyword_list_never_matches_keyword_style() {
        let hl = GenericSyntaxHighlighter::new(&LanguageSpec::new(vec![], vec![";"]));
        let text = "foo; bar";
        let spans = hl.compute_highlighting(text);
        assert!(!spans.iter().any(|(_, s)| *s == Style::Keyword));
    }
}
