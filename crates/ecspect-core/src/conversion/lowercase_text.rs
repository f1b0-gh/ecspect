//! Unicode default lowercase, bounded before allocating generated UTF-8 text.
pub(super) fn normalize(text: &str, max_bytes: usize) -> Option<String> {
    // Contextual final sigma changes the chosen scalar, but not its UTF-8 size.
    // Counting scalar lowercase expansions therefore also bounds str::to_lowercase.
    text.chars()
        .flat_map(char::to_lowercase)
        .try_fold(0usize, |size, ch| {
            size.checked_add(ch.len_utf8())
                .filter(|size| *size <= max_bytes)
        })?;
    Some(text.to_lowercase())
}
