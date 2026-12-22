use std::ops::Range;

use egui::text::LayoutJob;
use egui::{Color32, FontId, TextFormat};

use crate::syntax::Style;

const KEYWORD: Color32 = Color32::from_rgb(0x00, 0x00, 0xc0);
const STRING: Color32 = Color32::from_rgb(0x00, 0x80, 0x00);
const NUMBER: Color32 = Color32::from_rgb(0xb5, 0x72, 0x1b);
const COMMENT: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
const PUNCTUATION: Color32 = Color32::from_rgb(0x44, 0x44, 0x44);
const ATTRIBUTE: Color32 = Color32::from_rgb(0xa6, 0x65, 0x0a);
const AT_RULE: Color32 = Color32::from_rgb(0x80, 0x00, 0xa0);
const PROPERTY: Color32 = Color32::from_rgb(0xa6, 0x65, 0x0a);
const HEX_COLOR: Color32 = Color32::from_rgb(0xb5, 0x72, 0x1b);
const MD_CODE: Color32 = Color32::from_rgb(0xa6, 0x65, 0x0a);
const MD_LINK: Color32 = Color32::from_rgb(0x00, 0x80, 0x00);

/// Аналог `syntax-highlighting.css` — стиль текста для каждого класса подсветки.
pub fn text_format(style: Style, font_id: FontId, default_color: Color32) -> TextFormat {
    let mut format = TextFormat {
        font_id,
        color: default_color,
        ..Default::default()
    };

    match style {
        Style::Keyword => {
            format.color = KEYWORD;
        }
        Style::String_ => {
            format.color = STRING;
        }
        Style::Number => {
            format.color = NUMBER;
        }
        Style::Comment => {
            format.color = COMMENT;
            format.italics = true;
        }
        Style::Punctuation => {
            format.color = PUNCTUATION;
        }
        Style::TagMark => {
            format.color = PUNCTUATION;
        }
        Style::AnyTag => {
            format.color = KEYWORD;
        }
        Style::Attribute => {
            format.color = ATTRIBUTE;
        }
        Style::AValue => {
            format.color = STRING;
        }
        Style::AtRule => {
            format.color = AT_RULE;
        }
        Style::Property => {
            format.color = PROPERTY;
        }
        Style::HexColor => {
            format.color = HEX_COLOR;
        }
        Style::MdHeader => {
            format.color = KEYWORD;
        }
        Style::MdBold => {}
        Style::MdItalic => {
            format.italics = true;
        }
        Style::MdCode => {
            format.color = MD_CODE;
        }
        Style::MdLink => {
            format.color = MD_LINK;
            format.underline = egui::Stroke::new(1.0_f32, MD_LINK);
        }
        Style::MdBlockquote => {
            format.color = COMMENT;
            format.italics = true;
        }
    }

    // Полужирные классы (аналог -fx-font-weight: bold в CSS) через увеличенный размер
    // недоступны напрямую без отдельного bold-шрифта — egui TextFormat не поддерживает
    // синтетическое утолщение сплошным шрифтом, поэтому используем цвет как основной
    // индикатор класса (совпадает с большинством языков, где полужирные классы уже
    // выделяются собственным цветом: keyword/anytag/tagmark/at-rule/md-header/md-bold).

    format
}

/// Строит `LayoutJob` для egui `TextEdit` из закэшированных `StyleSpans`
/// (аналог `codeArea.setStyleSpans(...)`, но применяется при раскладке текста
/// на каждом кадре, а не хранится в самом виджете).
///
/// Все подсветчики (`syntax::*`) гарантированно отдают спаны уже
/// отсортированными по возрастанию `start` и без перекрытий (однопроходный
/// обход непересекающихся regex-совпадений) — поэтому здесь их не нужно
/// клонировать и пересортировывать на каждом кадре раскладки.
pub fn build_layout_job(
    text: &str,
    spans: &[(Range<usize>, Style)],
    font_id: FontId,
    default_color: Color32,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    if spans.is_empty() {
        job.append(
            text,
            0.0,
            TextFormat {
                font_id,
                color: default_color,
                ..Default::default()
            },
        );
        return job;
    }

    let mut cursor = 0usize;
    for (range, style) in spans {
        // Пока подсветка не пересчитана (debounce), диапазоны относятся к старому тексту:
        // они могут выходить за его конец или попадать в середину многобайтового символа.
        let end = range.end.min(text.len());
        if range.start < cursor
            || range.start >= end
            || !text.is_char_boundary(range.start)
            || !text.is_char_boundary(end)
        {
            continue;
        }
        if range.start > cursor {
            job.append(
                &text[cursor..range.start],
                0.0,
                TextFormat {
                    font_id: font_id.clone(),
                    color: default_color,
                    ..Default::default()
                },
            );
        }
        job.append(&text[range.start..end], 0.0, text_format(*style, font_id.clone(), default_color));
        cursor = end;
    }
    if cursor < text.len() {
        job.append(
            &text[cursor..],
            0.0,
            TextFormat {
                font_id,
                color: default_color,
                ..Default::default()
            },
        );
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_spans_do_not_panic_on_multibyte_text() {
        // спаны посчитаны для старого текста, а он с тех пор изменился
        let spans = [(0..15, Style::Comment), (15..19, Style::Keyword), (40..50, Style::Number)];
        for text in ["\n// привет", "// приве", "ж", ""] {
            let job = build_layout_job(text, &spans, FontId::monospace(15.0), Color32::BLACK);
            assert_eq!(job.text, text, "раскладка должна содержать весь текст без потерь");
        }
    }
}
