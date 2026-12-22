use std::collections::VecDeque;
use std::path::PathBuf;

use eframe::egui;
use egui::{Color32, FontId, RichText};

use crate::colors;
use crate::tab::TabContent;
use crate::text_utils::{byte_to_char_index, char_index_to_byte};

const MONOSPACE_SIZE: f32 = 15.0;
/// Родной размер значков в `assets/` и стандарт панелей редакторов вроде Notepad++.
const TOOLBAR_ICON_SIZE: f32 = 16.0;
const MENU_WIDTH: f32 = 180.0;
const CONFIRM_WINDOW_ID: &str = "confirm_close_window";

enum ConfirmContext {
    ExitApp,
    CloseTab(u64),
}

struct PendingConfirm {
    context: ConfirmContext,
    queue: VecDeque<u64>,
}

/// Главное приложение — аналог `MainFormController` + `MainForm`.
pub struct NotepadMApp {
    tabs: Vec<TabContent>,
    current: usize,
    next_id: u64,
    new_file_counter: u32,

    find_open: bool,
    find_text: String,
    replace_text: String,
    match_case: bool,
    find_status: String,
    focus_find_field: bool,

    about_open: bool,
    /// (заголовок, текст) — аналог `Alert` (ERROR/WARNING) с `showAndWait()`.
    message_dialog: Option<(String, String)>,

    pending_confirm: Option<PendingConfirm>,
    exit_requested: bool,
}

impl NotepadMApp {
    pub fn new() -> Self {
        let mut app = Self {
            tabs: Vec::new(),
            current: 0,
            next_id: 0,
            new_file_counter: 0,
            find_open: false,
            find_text: String::new(),
            replace_text: String::new(),
            match_case: false,
            find_status: String::new(),
            focus_find_field: false,
            about_open: false,
            message_dialog: None,
            pending_confirm: None,
            exit_requested: false,
        };
        // ни один файл не открыт при старте — создаём пустой документ по умолчанию
        app.new_tab();
        app
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    fn current_tab(&self) -> Option<&TabContent> {
        self.tabs.get(self.current)
    }

    fn current_tab_mut(&mut self) -> Option<&mut TabContent> {
        self.tabs.get_mut(self.current)
    }

    fn create_tab(&mut self, base_title: String, content: String, file: Option<PathBuf>) {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(TabContent::new(id, base_title, content, file));
        self.current = self.tabs.len() - 1;
    }

    /// Создаёт пустую вкладку с уникальным именем (аналог `MainFormController.newTab()`).
    fn new_tab(&mut self) {
        self.new_file_counter += 1;
        let title = format!("New File {}", self.new_file_counter);
        self.create_tab(title, String::new(), None);
    }

    fn open_file(&mut self) {
        let dialog = add_text_file_filters(rfd::FileDialog::new().set_title("Open File"), true);
        if let Some(path) = dialog.pick_file() {
            match std::fs::read_to_string(&path) {
                Ok(content) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    self.create_tab(name, content, Some(path));
                }
                Err(e) => {
                    self.message_dialog =
                        Some(("Open Error".to_string(), format!("Could not open file:\n{e}")));
                }
            }
        }
    }

    /// Аналог `saveTab(Tab, TabContent)`.
    fn save_tab(&mut self, idx: usize) -> bool {
        let is_new_file = self.tabs[idx].file.is_none();
        let path = if let Some(p) = self.tabs[idx].file.clone() {
            p
        } else {
            let dialog = add_text_file_filters(rfd::FileDialog::new().set_title("Save File"), false);
            match dialog.save_file() {
                Some(p) => p,
                None => return false,
            }
        };

        match std::fs::write(&path, &self.tabs[idx].content) {
            Ok(()) => {
                let base_title = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let tab = &mut self.tabs[idx];
                tab.file = Some(path);
                tab.base_title = base_title;
                tab.dirty = false;
                if is_new_file {
                    // расширение файла стало известно только сейчас — подбираем подсветку и применяем сразу
                    tab.refresh_highlighter_for_name();
                }
                true
            }
            Err(e) => {
                self.message_dialog =
                    Some(("Save Error".to_string(), format!("Could not save file:\n{e}")));
                false
            }
        }
    }

    fn save_current(&mut self) {
        if !self.tabs.is_empty() {
            self.save_tab(self.current);
        }
    }

    /// true = можно закрывать приложение/вкладку немедленно (нет несохранённых изменений).
    fn request_close_tab(&mut self, idx: usize) {
        let id = self.tabs[idx].id;
        if !self.tabs[idx].dirty {
            self.remove_tab_by_id(id);
            return;
        }
        self.current = idx;
        let mut queue = VecDeque::new();
        queue.push_back(id);
        self.pending_confirm = Some(PendingConfirm {
            context: ConfirmContext::CloseTab(id),
            queue,
        });
    }

    /// Аналог `onExitAction` / `canClose()`.
    fn request_exit(&mut self) {
        let ids: VecDeque<u64> = self.tabs.iter().filter(|t| t.dirty).map(|t| t.id).collect();
        if ids.is_empty() {
            self.exit_requested = true;
        } else {
            self.pending_confirm = Some(PendingConfirm {
                context: ConfirmContext::ExitApp,
                queue: ids,
            });
        }
    }

    fn remove_tab_by_id(&mut self, id: u64) {
        // Запоминаем id реально активной вкладки: закрытие вкладки в фоне не должно
        // переключать фокус на другую вкладку (аналог поведения JavaFX TabPane, где
        // закрытие неактивного таба сохраняет текущий выбор).
        let active_id = self.tabs.get(self.current).map(|t| t.id);

        let Some(idx) = self.index_of(id) else { return };
        self.tabs.remove(idx);

        if self.tabs.is_empty() {
            self.current = 0;
            return;
        }

        match active_id {
            Some(active_id) if active_id != id => {
                // активная вкладка не та, что закрывали — находим её новый индекс
                self.current = self.index_of(active_id).unwrap_or_else(|| self.current.min(self.tabs.len() - 1));
            }
            _ => {
                // закрывали как раз активную вкладку — выбираем соседнюю
                self.current = self.current.min(self.tabs.len() - 1);
            }
        }
    }

    fn advance_pending_confirm(&mut self) {
        let done = if let Some(pending) = &mut self.pending_confirm {
            pending.queue.pop_front();
            pending.queue.is_empty()
        } else {
            false
        };
        if done {
            self.finish_pending_confirm();
        }
    }

    fn finish_pending_confirm(&mut self) {
        if let Some(pending) = self.pending_confirm.take() {
            match pending.context {
                ConfirmContext::ExitApp => self.exit_requested = true,
                ConfirmContext::CloseTab(id) => self.remove_tab_by_id(id),
            }
        }
    }

    fn cut(&mut self) {
        if let Some(tab) = self.current_tab_mut() {
            let sel = tab.safe_selection();
            if sel.start < sel.end {
                let selected = tab.content[sel.clone()].to_string();
                if let Ok(mut clipboard) = arboard::Clipboard::new() {
                    let _ = clipboard.set_text(selected);
                }
                tab.content.replace_range(sel.clone(), "");
                tab.pending_selection = Some((sel.start, sel.start));
            }
        }
    }

    fn copy(&mut self) {
        if let Some(tab) = self.current_tab() {
            let sel = tab.safe_selection();
            if sel.start < sel.end {
                let selected = tab.content[sel].to_string();
                if let Ok(mut clipboard) = arboard::Clipboard::new() {
                    let _ = clipboard.set_text(selected);
                }
                return;
            }
        } else {
            return;
        }
        self.message_dialog = Some((
            "No Text Selected".to_string(),
            "Please select some text to copy.".to_string(),
        ));
    }

    fn paste(&mut self) {
        let clip = arboard::Clipboard::new().ok().and_then(|mut c| c.get_text().ok());
        if let (Some(clip), Some(tab)) = (clip, self.current_tab_mut()) {
            let sel = tab.safe_selection();
            tab.content.replace_range(sel.start..sel.end, &clip);
            let new_pos = sel.start + clip.len();
            tab.pending_selection = Some((new_pos, new_pos));
        }
    }

    fn undo(&mut self) {
        if let Some(tab) = self.current_tab_mut() {
            tab.undo();
        }
    }

    fn redo(&mut self) {
        if let Some(tab) = self.current_tab_mut() {
            tab.redo();
        }
    }

    /// Аналог `onFindAction`.
    fn open_find_replace(&mut self) {
        if let Some(tab) = self.current_tab() {
            let sel = tab.safe_selection();
            if sel.start < sel.end {
                self.find_text = tab.content[sel].to_string();
            }
        }
        self.find_status.clear();
        self.find_open = true;
        self.focus_find_field = true;
    }

    /// Аналог `findNext()`.
    fn find_next(&mut self) {
        let match_case = self.match_case;
        let needle_original = self.find_text.clone();
        if needle_original.is_empty() {
            return;
        }
        let Some(tab) = self.current_tab_mut() else { return };

        let haystack_owned;
        let needle_owned;
        let (haystack, needle): (&str, &str) = if match_case {
            (tab.content.as_str(), needle_original.as_str())
        } else {
            // to_ascii_lowercase (не to_lowercase) намеренно: гарантирует то же байтовое
            // смещение, что и в оригинальном тексте — полный to_lowercase() может менять
            // длину в байтах для отдельных символов (например 'İ'), что сдвинет офсеты.
            haystack_owned = tab.content.to_ascii_lowercase();
            needle_owned = needle_original.to_ascii_lowercase();
            (haystack_owned.as_str(), needle_owned.as_str())
        };

        let from = tab.safe_selection().end;
        let found = haystack[from..]
            .find(needle)
            .map(|p| p + from)
            .or_else(|| haystack.find(needle));

        match found {
            Some(start) => {
                let end = start + needle.len();
                tab.pending_selection = Some((start, end));
                self.find_status.clear();
            }
            None => {
                self.find_status = "Phrase not found.".to_string();
            }
        }
    }

    /// Аналог `replaceCurrent()`.
    fn replace_current(&mut self) {
        let match_case = self.match_case;
        let needle = self.find_text.clone();
        let replacement = self.replace_text.clone();
        if needle.is_empty() {
            return;
        }
        if let Some(tab) = self.current_tab_mut() {
            let sel = tab.safe_selection();
            let selected = &tab.content[sel.clone()];
            let matches_selection = if match_case {
                selected == needle
            } else {
                selected.eq_ignore_ascii_case(&needle)
            };
            if matches_selection {
                tab.content.replace_range(sel.clone(), &replacement);
                let new_end = sel.start + replacement.len();
                tab.selection = sel.start..new_end;
            }
        }
        self.find_next();
    }

    /// Аналог `replaceAll()` — одна замена всего текста, одна запись в истории Undo.
    fn replace_all(&mut self) {
        let match_case = self.match_case;
        let needle = self.find_text.clone();
        let replacement = self.replace_text.clone();
        if needle.is_empty() {
            return;
        }
        let Some(tab) = self.current_tab_mut() else { return };

        let text = tab.content.clone();
        let mut result = String::with_capacity(text.len());
        let mut count = 0usize;
        let mut pos = 0usize;

        if match_case {
            while let Some(idx) = text[pos..].find(&needle) {
                let idx = pos + idx;
                result.push_str(&text[pos..idx]);
                result.push_str(&replacement);
                pos = idx + needle.len();
                count += 1;
            }
        } else {
            // to_ascii_lowercase (не to_lowercase): сохраняет байтовые смещения идентичными
            // исходному тексту (см. комментарий в find_next).
            let haystack = text.to_ascii_lowercase();
            let needle_lower = needle.to_ascii_lowercase();
            while let Some(idx) = haystack[pos..].find(&needle_lower) {
                let idx = pos + idx;
                result.push_str(&text[pos..idx]);
                result.push_str(&replacement);
                pos = idx + needle_lower.len();
                count += 1;
            }
        }
        result.push_str(&text[pos..]);

        if count == 0 {
            self.find_status = "Phrase not found.".to_string();
            return;
        }

        tab.content = result;
        tab.pending_selection = Some((0, 0));
        self.find_status = format!("Replaced {count} occurrence(s).");
    }

    fn draw_menu_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    ui.set_min_width(MENU_WIDTH);
                    if menu_item(ui, "New", "Ctrl+N") {
                        self.new_tab();
                    }
                    if menu_item(ui, "Open...", "Ctrl+O") {
                        self.open_file();
                    }
                    if menu_item(ui, "Save", "Ctrl+S") {
                        self.save_current();
                    }
                    ui.separator();
                    if menu_item(ui, "Exit", "") {
                        self.request_exit();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    ui.set_min_width(MENU_WIDTH);
                    if menu_item(ui, "Undo", "Ctrl+Z") {
                        self.undo();
                    }
                    if menu_item(ui, "Redo", "Ctrl+Y") {
                        self.redo();
                    }
                    ui.separator();
                    if menu_item(ui, "Cut", "Ctrl+X") {
                        self.cut();
                    }
                    if menu_item(ui, "Copy", "Ctrl+C") {
                        self.copy();
                    }
                    if menu_item(ui, "Paste", "Ctrl+V") {
                        self.paste();
                    }
                    ui.separator();
                    if menu_item(ui, "Find/Replace...", "Ctrl+F") {
                        self.open_find_replace();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if menu_item(ui, "About", "") {
                        self.about_open = true;
                    }
                });
            });
        });
    }

    fn draw_toolbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.spacing_mut().button_padding = egui::vec2(4.0, 4.0);

                if icon_button(ui, egui::include_image!("../assets/New.png"), "New (Ctrl+N)").clicked() {
                    self.new_tab();
                }
                if icon_button(ui, egui::include_image!("../assets/Open.png"), "Open (Ctrl+O)").clicked() {
                    self.open_file();
                }
                if icon_button(ui, egui::include_image!("../assets/Save.png"), "Save (Ctrl+S)").clicked() {
                    self.save_current();
                }
                ui.separator();
                if icon_button(ui, egui::include_image!("../assets/Undo.png"), "Undo (Ctrl+Z)").clicked() {
                    self.undo();
                }
                ui.separator();
                if icon_button(ui, egui::include_image!("../assets/Cut.png"), "Cut (Ctrl+X)").clicked() {
                    self.cut();
                }
                if icon_button(ui, egui::include_image!("../assets/Copy.png"), "Copy (Ctrl+C)").clicked() {
                    self.copy();
                }
                if icon_button(ui, egui::include_image!("../assets/Paste.png"), "Paste (Ctrl+V)").clicked() {
                    self.paste();
                }
                ui.separator();
                if icon_button(ui, egui::include_image!("../assets/Find.png"), "Find/Replace (Ctrl+F)").clicked() {
                    self.open_find_replace();
                }
                ui.separator();
                // Кнопки форматирования из оригинала: rich-text редактора нет, поэтому неактивны.
                ui.add_enabled_ui(false, |ui| {
                    icon_button(ui, egui::include_image!("../assets/Text_bold.png"), "Bold");
                    icon_button(ui, egui::include_image!("../assets/Text_italics.png"), "Italic");
                    icon_button(ui, egui::include_image!("../assets/Text_underline.png"), "Underline");
                });
            });
        });
    }

    fn draw_tab_strip(&mut self, ctx: &egui::Context) {
        let mut select: Option<usize> = None;
        let mut close: Option<usize> = None;

        egui::TopBottomPanel::top("tab_strip").show(ctx, |ui| {
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (idx, tab) in self.tabs.iter().enumerate() {
                        ui.group(|ui| {
                            if ui
                                .selectable_label(idx == self.current, tab.display_title())
                                .clicked()
                            {
                                select = Some(idx);
                            }
                            if ui.small_button("x").clicked() {
                                close = Some(idx);
                            }
                        });
                    }
                });
            });
        });

        if let Some(idx) = select {
            self.current = idx;
        }
        if let Some(idx) = close {
            self.request_close_tab(idx);
        }
    }

    fn draw_editor(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.tabs.is_empty() {
                return;
            }
            let idx = self.current;
            let tab_id = self.tabs[idx].id;
            let editor_id = egui::Id::new(("code_editor", tab_id));

            if let Some((start_byte, end_byte)) = self.tabs[idx].pending_selection.take() {
                let text = &self.tabs[idx].content;
                let start_char = byte_to_char_index(text, start_byte);
                let end_char = byte_to_char_index(text, end_byte);
                apply_pending_selection(ctx, editor_id, start_char, end_char);
            }

            let font_id = FontId::monospace(MONOSPACE_SIZE);
            let default_color = ui.visuals().text_color();
            let spans = self.tabs[idx].spans.clone();

            egui::ScrollArea::both()
                .id_salt(("editor_scroll", tab_id))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let gutter_text = self.tabs[idx].gutter_text.clone();
                        ui.add(
                            egui::Label::new(
                                RichText::new(gutter_text.as_str())
                                    .font(font_id.clone())
                                    .color(Color32::GRAY),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend),
                        );

                        let mut layouter = move |ui: &egui::Ui, text: &str, wrap_width: f32| {
                            let mut job = colors::build_layout_job(text, &spans, font_id.clone(), default_color);
                            job.wrap.max_width = wrap_width;
                            ui.fonts(|f| f.layout_job(job))
                        };

                        let output = egui::TextEdit::multiline(&mut self.tabs[idx].content)
                            .id(editor_id)
                            .desired_width(f32::INFINITY)
                            .desired_rows(20)
                            .frame(false)
                            .layouter(&mut layouter)
                            .show(ui);

                        if let Some(range) = output.cursor_range {
                            let a = range.primary.ccursor.index;
                            let b = range.secondary.ccursor.index;
                            let text = &self.tabs[idx].content;
                            let byte_a = char_index_to_byte(text, a);
                            let byte_b = char_index_to_byte(text, b);
                            self.tabs[idx].selection = byte_a.min(byte_b)..byte_a.max(byte_b);
                            self.tabs[idx].cursor_line = range.primary.rcursor.row + 1;
                            self.tabs[idx].cursor_col = range.primary.rcursor.column + 1;
                        }
                    });
                });

            self.tabs[idx].poll_changes();
        });
    }

    fn draw_status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(tab) = self.current_tab() {
                    ui.label(format!("Ln {}, Col {}", tab.cursor_line, tab.cursor_col));
                    let selection_len = tab.selection.end.saturating_sub(tab.selection.start);
                    if selection_len > 0 {
                        ui.label(format!("Selected: {selection_len}"));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label("UTF-8");
                        ui.separator();
                        let name = tab.file.as_ref().and_then(|f| f.file_name()).map(|n| n.to_string_lossy().to_string());
                        ui.label(crate::syntax::name_for_file_name(name.as_deref().unwrap_or(&tab.base_title)));
                        ui.separator();
                        ui.label(format!("Lines: {}  Chars: {}", tab.line_count, tab.char_count));
                    });
                }
            });
        });
    }

    fn draw_find_replace(&mut self, ctx: &egui::Context) {
        if !self.find_open {
            return;
        }
        let mut open = self.find_open;
        let mut find_next_clicked = false;
        let mut replace_clicked = false;
        let mut replace_all_clicked = false;
        let mut close_clicked = false;

        egui::Window::new("Find and Replace")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                egui::Grid::new("find_replace_grid").num_columns(2).show(ui, |ui| {
                    ui.label("Find:");
                    let response = ui.text_edit_singleline(&mut self.find_text);
                    if self.focus_find_field {
                        response.request_focus();
                        self.focus_find_field = false;
                    }
                    ui.end_row();

                    ui.label("Replace with:");
                    ui.text_edit_singleline(&mut self.replace_text);
                    ui.end_row();

                    ui.label("");
                    ui.checkbox(&mut self.match_case, "Match case");
                    ui.end_row();

                    ui.label("");
                    ui.horizontal(|ui| {
                        if ui.button("Find Next").clicked() {
                            find_next_clicked = true;
                        }
                        if ui.button("Replace").clicked() {
                            replace_clicked = true;
                        }
                        if ui.button("Replace All").clicked() {
                            replace_all_clicked = true;
                        }
                        if ui.button("Close").clicked() {
                            close_clicked = true;
                        }
                    });
                    ui.end_row();

                    ui.label("");
                    ui.label(&self.find_status);
                    ui.end_row();
                });
            });

        self.find_open = open && !close_clicked;
        if find_next_clicked {
            self.find_next();
        }
        if replace_clicked {
            self.replace_current();
        }
        if replace_all_clicked {
            self.replace_all();
        }
    }

    fn draw_about(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        let mut open = self.about_open;
        egui::Window::new("NotepadM")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.heading("NotepadM");
                ui.label("Autor is Marat Shalmanov.");
                ui.label("Version: 1.0");
                ui.label("© 2026 All rights reserved.");
            });
        self.about_open = open;
    }

    fn draw_message_dialog(&mut self, ctx: &egui::Context) {
        let Some((title, message)) = self.message_dialog.clone() else { return };
        let mut open = true;
        let mut ok_clicked = false;
        egui::Window::new(title)
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label(message);
                if ui.button("OK").clicked() {
                    ok_clicked = true;
                }
            });
        if !open || ok_clicked {
            self.message_dialog = None;
        }
    }

    fn draw_confirm(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.pending_confirm else { return };
        let Some(&id) = pending.queue.front() else {
            self.finish_pending_confirm();
            return;
        };
        let Some(idx) = self.index_of(id) else {
            self.advance_pending_confirm();
            return;
        };
        self.current = idx;
        let title = self.tabs[idx].base_title.clone();

        let mut save_clicked = false;
        let mut dont_save_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new("NotepadM")
            .id(egui::Id::new(CONFIRM_WINDOW_ID))
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(format!("Do you want to save changes to \"{title}\"?"));
                ui.label("Your changes will be lost if you don't save them.");
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        save_clicked = true;
                    }
                    if ui.button("Don't Save").clicked() {
                        dont_save_clicked = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        if save_clicked {
            if self.save_tab(idx) {
                self.advance_pending_confirm();
            } else {
                self.pending_confirm = None;
            }
        } else if dont_save_clicked {
            self.advance_pending_confirm();
        } else if cancel_clicked {
            self.pending_confirm = None;
        }
    }
}

impl eframe::App for NotepadMApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && self.pending_confirm.is_none() && !self.exit_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.request_exit();
        }

        // Ctrl+Z/Y/X/C/V обрабатывает сам TextEdit; здесь только команды приложения.
        // Пока открыт вопрос о сохранении, они не действуют.
        if self.pending_confirm.is_none() {
            let pressed = |key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, key));
            if pressed(egui::Key::N) {
                self.new_tab();
            }
            if pressed(egui::Key::O) {
                self.open_file();
            }
            if pressed(egui::Key::S) {
                self.save_current();
            }
            if pressed(egui::Key::F) {
                self.open_find_replace();
            }
        }

        self.draw_menu_bar(ctx);
        self.draw_toolbar(ctx);
        self.draw_tab_strip(ctx);
        self.draw_status_bar(ctx);
        self.draw_editor(ctx);

        self.draw_find_replace(ctx);
        self.draw_about(ctx);
        self.draw_message_dialog(ctx);
        self.draw_confirm(ctx);

        if self.exit_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn icon_button(ui: &mut egui::Ui, image: egui::ImageSource<'_>, tooltip: &str) -> egui::Response {
    let image = egui::Image::new(image).fit_to_exact_size(egui::Vec2::splat(TOOLBAR_ICON_SIZE));
    ui.add(egui::Button::image(image)).on_hover_text(tooltip)
}

/// Пункт меню с подсказкой горячей клавиши; при клике закрывает меню.
fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    let clicked = ui.add(egui::Button::new(label).shortcut_text(shortcut)).clicked();
    if clicked {
        ui.close_menu();
    }
    clicked
}

fn apply_pending_selection(ctx: &egui::Context, id: egui::Id, start_char: usize, end_char: usize) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let range = egui::text_selection::CCursorRange::two(
        egui::text::CCursor::new(start_char),
        egui::text::CCursor::new(end_char),
    );
    state.cursor.set_char_range(Some(range));
    state.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

/// Аналог `addTextFileExtensionFilters` — фильтры расширений для диалогов Open/Save.
/// Для Open список тот же, что и для Save, но по умолчанию выбраны "все файлы".
fn add_text_file_filters(mut dialog: rfd::FileDialog, is_open: bool) -> rfd::FileDialog {
    const FILTERS: [(&str, &[&str]); 10] = [
        ("Text Files", &["txt"]),
        ("Java Files", &["java"]),
        ("C/C++ Files", &["c", "h", "cpp", "cc", "cxx", "hpp", "hh"]),
        ("C# Files", &["cs"]),
        ("Web Files", &["js", "jsx", "ts", "tsx", "html", "htm", "css"]),
        ("Python Files", &["py", "pyw"]),
        ("JSON Files", &["json"]),
        ("XML Files", &["xml"]),
        ("Markdown Files", &["md", "markdown"]),
        ("Shell/Script Files", &["sh", "bash", "zsh", "bat", "cmd", "ps1"]),
    ];

    if is_open {
        dialog = dialog.add_filter("All Files", &["*"]);
    }
    for (name, exts) in FILTERS {
        dialog = dialog.add_filter(name, exts);
    }
    if !is_open {
        dialog = dialog.add_filter("All Files", &["*"]);
    }
    dialog
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with_content(content: &str) -> NotepadMApp {
        let mut app = NotepadMApp::new();
        app.tabs[0].content = content.to_string();
        app.tabs[0].last_seen_content = content.to_string();
        app.tabs[0].selection = 0..0;
        app
    }

    #[test]
    fn find_next_case_sensitive_finds_exact_case_only() {
        let mut app = app_with_content("Hello world, hello Rust");
        app.find_text = "hello".to_string();
        app.match_case = true;
        app.find_next();
        assert_eq!(app.tabs[0].pending_selection, Some((13, 18)));
        assert!(app.find_status.is_empty());
    }

    #[test]
    fn find_next_case_insensitive_wraps_around() {
        let mut app = app_with_content("Hello world");
        app.find_text = "hello".to_string();
        app.match_case = false;
        app.tabs[0].selection = 0..5; // как будто "Hello" уже было найдено ранее
        app.find_next();
        assert_eq!(app.tabs[0].pending_selection, Some((0, 5)));
    }

    #[test]
    fn find_next_not_found_sets_status_and_no_pending_selection() {
        let mut app = app_with_content("abc");
        app.find_text = "xyz".to_string();
        app.find_next();
        assert_eq!(app.find_status, "Phrase not found.");
        assert!(app.tabs[0].pending_selection.is_none());
    }

    #[test]
    fn find_next_case_insensitive_byte_offsets_stay_aligned_with_original_text() {
        // Регрессионный тест на найденный код-ревью баг: ASCII case-fold не должен
        // сдвигать байтовые смещения относительно оригинального текста, даже когда
        // в тексте есть не-ASCII символы, которые `to_lowercase()` мог бы удлинить/укоротить.
        let mut app = app_with_content("İ FOO İ");
        app.find_text = "foo".to_string();
        app.match_case = false;
        app.find_next();
        let (start, end) = app.tabs[0].pending_selection.expect("match should be found");
        assert_eq!(&app.tabs[0].content[start..end], "FOO");
    }

    #[test]
    fn replace_current_replaces_matching_selection_then_finds_next() {
        let mut app = app_with_content("foo foo foo");
        app.find_text = "foo".to_string();
        app.replace_text = "bar".to_string();
        app.match_case = true;
        app.tabs[0].selection = 0..3;
        app.replace_current();
        assert_eq!(app.tabs[0].content, "bar foo foo");
        assert_eq!(app.tabs[0].pending_selection, Some((4, 7)));
    }

    #[test]
    fn replace_all_case_insensitive_counts_and_replaces_all_occurrences() {
        let mut app = app_with_content("Foo foo FOO bar");
        app.find_text = "foo".to_string();
        app.replace_text = "baz".to_string();
        app.match_case = false;
        app.replace_all();
        assert_eq!(app.tabs[0].content, "baz baz baz bar");
        assert_eq!(app.find_status, "Replaced 3 occurrence(s).");
    }

    #[test]
    fn replace_all_case_insensitive_stays_aligned_with_non_ascii_text() {
        let mut app = app_with_content("İ foo İ FOO İ");
        app.find_text = "foo".to_string();
        app.replace_text = "X".to_string();
        app.match_case = false;
        app.replace_all();
        assert_eq!(app.tabs[0].content, "İ X İ X İ");
        assert_eq!(app.find_status, "Replaced 2 occurrence(s).");
    }

    #[test]
    fn replace_all_not_found_sets_status_and_leaves_content_unchanged() {
        let mut app = app_with_content("abc");
        app.find_text = "xyz".to_string();
        app.replace_text = "q".to_string();
        app.replace_all();
        assert_eq!(app.tabs[0].content, "abc");
        assert_eq!(app.find_status, "Phrase not found.");
    }

    #[test]
    fn stale_selection_does_not_panic() {
        // выделение осталось от более длинного текста (например, после Undo)
        for stale in [3..5, 20..30] {
            let mut app = app_with_content("привет");
            app.find_text = "в".to_string();
            app.replace_text = "В".to_string();
            app.tabs[0].selection = stale.clone();
            app.find_next();
            app.replace_current();
            app.tabs[0].selection = stale;
            app.open_find_replace();
        }
    }

    #[test]
    fn closing_background_tab_preserves_active_tab() {
        let mut app = NotepadMApp::new(); // "New File 1"
        app.new_tab(); // "New File 2"
        app.new_tab(); // "New File 3"
        app.new_tab(); // "New File 4"
        app.current = 2; // пользователь смотрит на "New File 3"
        let active_id = app.tabs[2].id;
        let id_to_close = app.tabs[0].id; // закрываем фоновую вкладку "New File 1"

        app.remove_tab_by_id(id_to_close);

        assert_eq!(
            app.tabs[app.current].id, active_id,
            "активная вкладка должна остаться той же после закрытия постороннего таба"
        );
    }

    #[test]
    fn closing_active_tab_selects_a_neighbor() {
        let mut app = NotepadMApp::new();
        app.new_tab();
        app.new_tab();
        app.current = 1;
        let id_to_close = app.tabs[1].id;

        app.remove_tab_by_id(id_to_close);

        assert_eq!(app.tabs.len(), 2);
        assert!(app.tabs.iter().all(|t| t.id != id_to_close));
        assert!(app.current < app.tabs.len());
    }
}
