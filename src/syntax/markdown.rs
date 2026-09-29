use std::ops::Range;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{Style, SyntaxHighlighter};

static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)(?P<CODEBLOCK>```(?s:.*?)```)|(?P<HEADER>^#{1,6}[^\n]*)|(?P<BLOCKQUOTE>^>[^\n]*)|(?P<CODE>`[^`\n]+`)|(?P<LINK>!?\[[^\]]*\]\([^)]*\))|(?P<BOLD>\*\*[^*\n]+\*\*|__[^_\n]+__)|(?P<ITALIC>\*[^*\n]+\*|_[^_\n]+_)",
    )
    .expect("valid markdown regex")
});

/// Подсветка Markdown: заголовки, код, ссылки, полужирный/курсив, цитаты.
pub struct MarkdownSyntaxHighlighter;

impl SyntaxHighlighter for MarkdownSyntaxHighlighter {
    fn compute_highlighting(&self, text: &str) -> Vec<(Range<usize>, Style)> {
        let mut spans = Vec::new();
        for caps in PATTERN.captures_iter(text) {
            let Ok(caps) = caps else { continue };
            let m = caps.get(0).unwrap();
            let style = if caps.name("CODEBLOCK").is_some() {
                Style::MdCode
            } else if caps.name("HEADER").is_some() {
                Style::MdHeader
            } else if caps.name("BLOCKQUOTE").is_some() {
                Style::MdBlockquote
            } else if caps.name("CODE").is_some() {
                Style::MdCode
            } else if caps.name("LINK").is_some() {
                Style::MdLink
            } else if caps.name("BOLD").is_some() {
                Style::MdBold
            } else if caps.name("ITALIC").is_some() {
                Style::MdItalic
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
    fn highlights_header_bold_italic_code_and_link() {
        let text = "# Title\n**bold** *italic* `code` [link](http://x)";
        let spans = MarkdownSyntaxHighlighter.compute_highlighting(text);
        let has = |style: Style, needle: &str| {
            spans.iter().any(|(r, s)| *s == style && &text[r.clone()] == needle)
        };
        assert!(has(Style::MdHeader, "# Title"));
        assert!(has(Style::MdBold, "**bold**"));
        assert!(has(Style::MdItalic, "*italic*"));
        assert!(has(Style::MdCode, "`code`"));
        assert!(has(Style::MdLink, "[link](http://x)"));
    }

    #[test]
    fn fenced_code_block_is_non_greedy_across_blocks() {
        let text = "```a```\ntext\n```b```";
        let spans = MarkdownSyntaxHighlighter.compute_highlighting(text);
        let code: Vec<&str> = spans
            .iter()
            .filter(|(_, s)| *s == Style::MdCode)
            .map(|(r, _)| &text[r.clone()])
            .collect();
        assert_eq!(code, vec!["```a```", "```b```"]);
    }
}
