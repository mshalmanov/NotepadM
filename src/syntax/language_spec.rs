/// Описание синтаксиса языка для `GenericSyntaxHighlighter`:
/// ключевые слова и правила однострочных/блочных комментариев.
pub struct LanguageSpec {
    pub keywords: Vec<&'static str>,
    pub line_comments: Vec<&'static str>,
    pub block_comment_start: Option<&'static str>,
    pub block_comment_end: Option<&'static str>,
    pub case_insensitive_keywords: bool,
}

impl LanguageSpec {
    pub fn new(keywords: Vec<&'static str>, line_comments: Vec<&'static str>) -> Self {
        Self {
            keywords,
            line_comments,
            block_comment_start: None,
            block_comment_end: None,
            case_insensitive_keywords: false,
        }
    }

    pub fn with_block(
        keywords: Vec<&'static str>,
        line_comments: Vec<&'static str>,
        block_comment_start: &'static str,
        block_comment_end: &'static str,
    ) -> Self {
        Self {
            keywords,
            line_comments,
            block_comment_start: Some(block_comment_start),
            block_comment_end: Some(block_comment_end),
            case_insensitive_keywords: false,
        }
    }

    pub fn case_insensitive(mut self) -> Self {
        self.case_insensitive_keywords = true;
        self
    }
}
