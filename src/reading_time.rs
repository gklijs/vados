//! How long a page takes to read, shown next to its date when main.json sets
//! `readingTime`. See `vados.allium`'s `ReadingTimeIsShown`.

/// Words a minute. Adults read non-fiction silently at around 240 words a
/// minute; 200 leaves room for readers who read slower, such as readers with
/// dyslexia or reading in a second language, without a dictionary per
/// language.
const WORDS_PER_MINUTE: usize = 200;

/// The minutes rendered content takes to read: its words at
/// `WORDS_PER_MINUTE`, rounded up, and at least one minute.
pub(crate) fn minutes(html: &str) -> u32 {
    let words = word_count(&crate::search::plain_text(html));
    u32::try_from(words.div_ceil(WORDS_PER_MINUTE).max(1)).unwrap_or(u32::MAX)
}

/// Words in plain text: runs of non-white space with a letter or digit in
/// them, so a dash or a bullet on its own doesn't count.
pub(crate) fn word_count(text: &str) -> usize {
    text.split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_counted_without_markup_or_lone_punctuation() {
        assert_eq!(
            word_count(&crate::search::plain_text(
                "<h2>Two words</h2><p>and <em>three</em> more - right?</p>"
            )),
            6
        );
    }

    #[test]
    fn reading_time_is_rounded_up_and_at_least_a_minute() {
        assert_eq!(minutes(""), 1);
        assert_eq!(minutes(&"word ".repeat(200)), 1);
        assert_eq!(minutes(&"word ".repeat(201)), 2);
        assert_eq!(minutes(&format!("<p>{}</p>", "woord ".repeat(1000))), 5);
    }
}
