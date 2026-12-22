use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::syntax::{self, Style, SyntaxHighlighter};

/// Задержка пересчёта подсветки после того, как пользователь перестал печатать
/// (аналог `successionEnds(Duration.ofMillis(500))` в Java-версии).
const HIGHLIGHT_DEBOUNCE: Duration = Duration::from_millis(500);
/// Максимальная глубина истории Undo/Redo на вкладку.
const MAX_UNDO_ENTRIES: usize = 500;

/// Содержимое вкладки: текст + файл, с которым она связана (`None`, пока не сохранена/открыта).
/// Аналог `MainFormController.TabContent`.
pub struct TabContent {
    pub id: u64,
    pub content: String,
    pub file: Option<PathBuf>,
    pub dirty: bool,
    /// Имя файла или "New File N", без индикатора "*".
    pub base_title: String,
    pub highlighter: Arc<dyn SyntaxHighlighter>,
    /// В `Rc`, чтобы каждый кадр не клонировать весь вектор при передаче в layouter
    /// egui `TextEdit` — только когда подсветка реально пересчитана.
    pub spans: Rc<Vec<(Range<usize>, Style)>>,
    /// Кэш для строки состояния и нумерации строк — пересчитывается только при
    /// реальном изменении текста, а не на каждом кадре (редактор перерисовывается
    /// непрерывно из-за мигающего курсора, пока у него есть фокус).
    pub line_count: usize,
    pub char_count: usize,
    pub gutter_text: Rc<String>,
    pending_since: Option<Instant>,
    pub undo_stack: Vec<String>,
    pub redo_stack: Vec<String>,
    /// Последний известный текст — используется для обнаружения правок пользователем.
    pub last_seen_content: String,
    /// Текущее выделение в байтовых смещениях (обновляется после отрисовки редактора).
    pub selection: Range<usize>,
    /// Строка/столбец каретки (1-based), для строки состояния.
    pub cursor_line: usize,
    pub cursor_col: usize,
    /// Выделение (в байтах), которое нужно применить к виджету редактора на
    /// следующем кадре — аналог `codeArea.selectRange(...)` + `requestFollowCaret()`.
    pub pending_selection: Option<(usize, usize)>,
}

impl TabContent {
    pub fn new(id: u64, base_title: String, content: String, file: Option<PathBuf>) -> Self {
        let highlighter = syntax::for_file_name(
            file.as_ref()
                .and_then(|f| f.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .as_deref()
                .unwrap_or(&base_title),
        );
        // подсвечиваем содержимое сразу при создании/открытии вкладки, не дожидаясь первой правки
        let spans = Rc::new(highlighter.compute_highlighting(&content));
        let (line_count, char_count, gutter_text) = compute_stats(&content);
        Self {
            id,
            last_seen_content: content.clone(),
            content,
            file,
            dirty: false,
            base_title,
            highlighter,
            spans,
            line_count,
            char_count,
            gutter_text: Rc::new(gutter_text),
            pending_since: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            selection: 0..0,
            cursor_line: 1,
            cursor_col: 1,
            pending_selection: None,
        }
    }

    /// Выделение, безопасное для среза `content`: после Undo/Redo и других правок
    /// сохранённые смещения могут выходить за конец текста или делить символ пополам.
    pub fn safe_selection(&self) -> Range<usize> {
        let floor = |mut i: usize| {
            i = i.min(self.content.len());
            while !self.content.is_char_boundary(i) {
                i -= 1;
            }
            i
        };
        floor(self.selection.start)..floor(self.selection.end)
    }

    /// "*" перед именем, если есть несохранённые изменения.
    pub fn display_title(&self) -> String {
        if self.dirty {
            format!("*{}", self.base_title)
        } else {
            self.base_title.clone()
        }
    }

    /// Вызывается каждый кадр после отрисовки редактора: обнаруживает правки
    /// пользователем и (с задержкой) пересчитывает подсветку синтаксиса.
    pub fn poll_changes(&mut self) {
        if self.content != self.last_seen_content {
            if !self.dirty {
                self.dirty = true;
            }
            self.push_undo_snapshot();
            self.last_seen_content = self.content.clone();
            self.recompute_stats();
            self.pending_since = Some(Instant::now());
        }

        if let Some(since) = self.pending_since {
            if since.elapsed() >= HIGHLIGHT_DEBOUNCE {
                self.recompute_highlighting();
                self.pending_since = None;
            }
        }
    }

    fn push_undo_snapshot(&mut self) {
        if self.undo_stack.last() != Some(&self.last_seen_content) {
            self.undo_stack.push(self.last_seen_content.clone());
            if self.undo_stack.len() > MAX_UNDO_ENTRIES {
                self.undo_stack.remove(0);
            }
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some(previous) = self.undo_stack.pop() {
            self.redo_stack.push(self.content.clone());
            self.content = previous.clone();
            self.last_seen_content = previous;
            self.recompute_highlighting();
            self.recompute_stats();
            self.dirty = true;
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.content.clone());
            self.content = next.clone();
            self.last_seen_content = next;
            self.recompute_highlighting();
            self.recompute_stats();
            self.dirty = true;
        }
    }

    pub fn recompute_highlighting(&mut self) {
        self.spans = Rc::new(self.highlighter.compute_highlighting(&self.content));
    }

    fn recompute_stats(&mut self) {
        let (line_count, char_count, gutter_text) = compute_stats(&self.content);
        self.line_count = line_count;
        self.char_count = char_count;
        self.gutter_text = Rc::new(gutter_text);
    }

    /// Пересчёт подсветки после первого сохранения (расширение файла стало известно
    /// только сейчас) — аналог обновления `tabContent.highlighter` в `saveTab(...)`.
    pub fn refresh_highlighter_for_name(&mut self) {
        self.highlighter = syntax::for_file_name(&self.base_title);
        self.recompute_highlighting();
    }
}

/// Число строк/символов и готовый текст для колонки нумерации строк —
/// считается один раз на изменение текста, а не на каждом кадре отрисовки.
fn compute_stats(content: &str) -> (usize, usize, String) {
    let line_count = content.lines().count().max(1);
    let char_count = content.chars().count();
    let mut gutter_text = String::with_capacity(line_count * 4);
    for i in 1..=line_count {
        gutter_text.push_str(&i.to_string());
        gutter_text.push('\n');
    }
    (line_count, char_count, gutter_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_tab_starts_clean_and_highlighted() {
        let tab = TabContent::new(0, "Test.java".to_string(), "class Foo {}".to_string(), None);
        assert!(!tab.dirty);
        assert_eq!(tab.display_title(), "Test.java");
        assert!(!tab.spans.is_empty(), "содержимое .java должно подсвечиваться сразу при создании");
    }

    #[test]
    fn editing_marks_dirty_and_updates_title() {
        let mut tab = TabContent::new(0, "New File 1".to_string(), String::new(), None);
        tab.content.push_str("hello");
        tab.poll_changes();
        assert!(tab.dirty);
        assert_eq!(tab.display_title(), "*New File 1");
    }

    #[test]
    fn undo_reverts_last_change_and_redo_reapplies_it() {
        let mut tab = TabContent::new(0, "New File 1".to_string(), String::new(), None);
        tab.content.push('a');
        tab.poll_changes();
        tab.content.push('b');
        tab.poll_changes();
        assert_eq!(tab.content, "ab");

        tab.undo();
        assert_eq!(tab.content, "a");

        tab.undo();
        assert_eq!(tab.content, "");

        tab.redo();
        assert_eq!(tab.content, "a");
        tab.redo();
        assert_eq!(tab.content, "ab");
    }

    #[test]
    fn saving_new_file_picks_highlighter_from_final_name() {
        let mut tab = TabContent::new(0, "New File 1".to_string(), "fn main() {}".to_string(), None);
        assert!(tab.spans.is_empty(), "у New File без расширения подсветки быть не должно");

        tab.base_title = "main.rs".to_string();
        tab.refresh_highlighter_for_name();
        assert!(tab.spans.iter().any(|(_, s)| *s == Style::Keyword), "после Save As .rs должна появиться подсветка ключевых слов");
    }
}
