//! Readability warnings for cognitive accessibility: very long sentences and
//! very long paragraphs, which are hard to follow for readers with dyslexia
//! or ADHD and for readers in a second language. Only counts words, so no
//! dictionary or readability formula is needed; sentence ends are found with
//! the site language's abbreviations in mind. See `vados.allium`'s
//! `ReadabilityIsChecked`.

use super::accessibility::rendered_content;
use super::{Finding, FindingKind};
use crate::reading_time::word_count;
use scraper::{ElementRef, Html, Selector};

/// A sentence longer than this many words gets a warning. Plain-language
/// guides advise 15 to 25 words on average; this only flags the sentences
/// well past that.
pub(super) const SENTENCE_WORD_LIMIT: usize = 40;

/// A paragraph longer than this many words gets a warning: a wall of text
/// that is easier to read split in two.
pub(super) const PARAGRAPH_WORD_LIMIT: usize = 150;

/// Stands in for a line break inside a block, which ends a sentence. Not
/// white space, which `split_whitespace` would drop: a private-use character.
const BREAK: &str = "\u{E000}";

/// Long sentences and paragraphs in one content reference.
pub(super) fn check_content_readability(
    source: &str,
    path: &str,
    location: &str,
    reference: &str,
    language: &str,
    findings: &mut Vec<Finding>,
) {
    let Some(html) = rendered_content(source, path, reference) else {
        return;
    };
    for (kind, detail) in readability_findings(&html, language) {
        findings.push(Finding {
            kind,
            location: String::from(location),
            detail: Some(detail),
        });
    }
}

/// What is hard to read in a piece of rendered content, as `(kind, detail)`
/// pairs in document order.
fn readability_findings(html: &str, language: &str) -> Vec<(FindingKind, String)> {
    let fragment = Html::parse_fragment(html);
    let blocks = Selector::parse("p, li, dt, dd, td, th, figcaption").expect("a valid selector");
    let mut found = vec![];
    for block in fragment.select(&blocks) {
        let mut text = String::new();
        block_text(block, &mut text);
        if block.value().name() == "p" {
            let words = word_count(&text);
            if words > PARAGRAPH_WORD_LIMIT {
                found.push((FindingKind::LongParagraph, detail(&text, words)));
            }
        }
        for sentence in sentences(&text, language) {
            let words = word_count(&sentence);
            if words > SENTENCE_WORD_LIMIT {
                found.push((FindingKind::LongSentence, detail(&sentence, words)));
            }
        }
    }
    found
}

/// The text a block holds itself: blocks nested in it are read on their own,
/// and code blocks aren't prose. A line break becomes `BREAK`.
fn block_text(element: ElementRef<'_>, text: &mut String) {
    for child in element.children() {
        if let Some(t) = child.value().as_text() {
            text.push_str(t);
        } else if let Some(child) = ElementRef::wrap(child) {
            match child.value().name() {
                "br" => {
                    text.push(' ');
                    text.push_str(BREAK);
                    text.push(' ');
                }
                "p" | "ul" | "ol" | "dl" | "table" | "blockquote" | "pre" | "figure" | "div"
                | "script" | "style" => {}
                _ => block_text(child, text),
            }
        }
    }
}

/// The sentences in a block of text, white space collapsed.
fn sentences(text: &str, language: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut sentences = vec![];
    let mut current: Vec<&str> = vec![];
    for (i, word) in words.iter().enumerate() {
        if *word == BREAK {
            if !current.is_empty() {
                sentences.push(current.join(" "));
                current.clear();
            }
            continue;
        }
        current.push(word);
        let next = words.get(i + 1).copied();
        if ends_sentence(word, next, language) {
            sentences.push(current.join(" "));
            current.clear();
        }
    }
    if !current.is_empty() {
        sentences.push(current.join(" "));
    }
    sentences
}

/// Whether `word` ends a sentence, given the word after it.
fn ends_sentence(word: &str, next: Option<&str>, language: &str) -> bool {
    let bare = word.trim_end_matches([')', ']', '"', '\'', '”', '’', '»']);
    let Some(last) = bare.chars().last() else {
        return false;
    };
    if !matches!(last, '.' | '!' | '?' | '…') {
        return false;
    }
    let Some(next) = next else {
        return true;
    };
    if next == BREAK {
        return true;
    }
    // A new sentence mostly starts with a capital, a digit or an opening
    // mark, but may start with a name written in lower case, so only an
    // ellipsis needs one: inside a sentence it trails off and goes on.
    let starts_sentence = next
        .trim_start_matches(['(', '[', '"', '\'', '“', '‘', '«', '¿', '¡'])
        .chars()
        .next()
        .is_some_and(|c| c.is_uppercase() || c.is_ascii_digit())
        || next.starts_with(['¿', '¡']);
    if last == '…' || bare.ends_with("..") {
        return starts_sentence;
    }
    last != '.' || !is_abbreviation(bare.trim_end_matches('.'), language)
}

/// Whether a word followed by a full stop is an abbreviation rather than the
/// end of a sentence. Missing one splits a sentence in two, which at worst
/// hides a long one; the other way round would report sentences that aren't
/// long. So: an initial, a run of short parts with stops between
/// them such as "e.g" or "d.w.z", a German ordinal such as "3", or one of the
/// language's common abbreviations. Abbreviations that mostly end a sentence,
/// such as "etc", are left out.
fn is_abbreviation(word: &str, language: &str) -> bool {
    let word = word.trim_start_matches(|c: char| !c.is_alphanumeric());
    let lower = word.to_lowercase();
    if lower.chars().count() == 1 && lower.chars().all(char::is_alphabetic) {
        return true;
    }
    if lower.contains('.')
        && lower
            .split('.')
            .all(|part| (1..=2).contains(&part.chars().count()))
    {
        return true;
    }
    let primary = language
        .split(['-', '_'])
        .next()
        .unwrap_or(language)
        .to_ascii_lowercase();
    if primary == "de"
        && (1..=2).contains(&lower.len())
        && lower.chars().all(|c| c.is_ascii_digit())
    {
        return true;
    }
    let list: &[&str] = match primary.as_str() {
        "nl" => &[
            "bijv", "bv", "dhr", "mevr", "mw", "drs", "ir", "ing", "mr", "dr", "prof", "nr", "ca",
            "zgn", "incl", "excl", "evt", "resp", "vgl", "blz", "st", "jl",
        ],
        "de" => &[
            "bzw", "ca", "vgl", "nr", "dr", "prof", "hr", "fr", "inkl", "ggf", "sog", "str",
            "evtl", "bspw", "abs", "max", "min",
        ],
        "fr" => &[
            "mme", "mlle", "mm", "dr", "pr", "env", "ex", "av", "bd", "chap", "réf", "tél", "vol",
        ],
        "es" => &[
            "sr", "sra", "srta", "dr", "dra", "ud", "uds", "vd", "vds", "pág", "núm", "aprox",
            "ej", "av", "avda", "tel", "vol",
        ],
        _ => &[
            "mr", "mrs", "ms", "dr", "prof", "st", "no", "vs", "approx", "incl", "fig", "jr", "sr",
            "inc", "ltd", "co", "cf", "al", "vol", "ch", "p", "pp",
        ],
    };
    list.contains(&lower.as_str())
}

/// A finding's detail: the start of the text and its length in words.
fn detail(text: &str, words: usize) -> String {
    let text = text.replace(BREAK, " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let start = if text.chars().count() <= 60 {
        text
    } else {
        format!(
            "{}...",
            text.chars().take(60).collect::<String>().trim_end()
        )
    };
    format!("{words} words: \"{start}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(text: &str, language: &str) -> Vec<String> {
        sentences(text, language)
    }

    #[test]
    fn sentences_end_at_a_stop_before_a_capital() {
        assert_eq!(
            split(
                "One here. Two there! Three? \"Four.\" (Five.) 6 is last.",
                "en"
            ),
            [
                "One here.",
                "Two there!",
                "Three?",
                "\"Four.\"",
                "(Five.)",
                "6 is last."
            ]
        );
    }

    #[test]
    fn an_ellipsis_before_a_lower_case_word_doesnt_end_a_sentence() {
        assert_eq!(split("Version 1.2 is out... and it works.", "en").len(), 1);
        assert_eq!(
            split("It trails off… so it goes. Then… Another.", "en").len(),
            3
        );
    }

    #[test]
    fn a_sentence_may_start_with_a_name_in_lower_case() {
        assert_eq!(split("Pick one up front. skilj uses tags.", "en").len(), 2);
    }

    #[test]
    fn abbreviations_and_initials_dont_end_a_sentence() {
        assert_eq!(
            split(
                "Ask Dr. Smith, e.g. On Monday. J. R. R. Tolkien wrote.",
                "en"
            )
            .len(),
            2
        );
        assert_eq!(
            split("Kijk bijv. Naar dit. Dat is d.w.z. Goed.", "nl").len(),
            2
        );
        assert_eq!(
            split("Am 3. Oktober, z.B. Heute. Im Jahr 2024. Danach.", "de").len(),
            3
        );
        assert_eq!(split("Vea p.ej. El libro. ¿Qué tal? ¡Bien!", "es").len(), 3);
    }

    #[test]
    fn etc_mostly_ends_a_sentence() {
        assert_eq!(split("Apples, pears, etc. Then more.", "en").len(), 2);
    }

    #[test]
    fn a_line_break_ends_a_sentence() {
        let findings = readability_findings(
            &format!("<p>{}<br>{}</p>", "word ".repeat(30), "word ".repeat(30)),
            "en",
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn a_long_sentence_is_reported_with_its_start_and_length() {
        let long = format!("This {}ends.", "word ".repeat(40));
        let findings = readability_findings(&format!("<p>Short one. {long}</p>"), "en");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].0, FindingKind::LongSentence);
        assert!(
            findings[0].1.starts_with("42 words: \"This word word"),
            "{}",
            findings[0].1
        );
        assert!(findings[0].1.ends_with("...\""), "{}", findings[0].1);
    }

    #[test]
    fn a_long_paragraph_is_reported_once() {
        let html = format!("<p>{}</p>", "Short sentence here. ".repeat(60));
        let findings = readability_findings(&html, "en");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].0, FindingKind::LongParagraph);
        assert!(findings[0].1.starts_with("180 words:"), "{}", findings[0].1);
    }

    #[test]
    fn nested_blocks_and_code_are_read_on_their_own_or_not_at_all() {
        let list = format!(
            "<ul><li>{}<ul><li>{}</li></ul></li></ul><pre><code>{}</code></pre>",
            "word ".repeat(30),
            "word ".repeat(30),
            "code ".repeat(200)
        );
        assert!(readability_findings(&list, "en").is_empty());
    }
}
