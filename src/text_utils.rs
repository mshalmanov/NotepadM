/// Переводит индекс символа (как использует `egui::text::CCursor`) в байтовое смещение.
pub fn char_index_to_byte(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(b, _)| b)
}

/// Переводит байтовое смещение в индекс символа.
pub fn byte_to_char_index(text: &str, byte_offset: usize) -> usize {
    text[..byte_offset.min(text.len())].chars().count()
}
