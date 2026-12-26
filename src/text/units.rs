//! Texts as Dart counts and orders them, by their UTF-16 units: every limit and every order the app has kept or sent goes
//! by these.
#![allow(dead_code)] // until the parts it is for are here
use std::cmp::Ordering;

pub fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The start of a text, `most` units of it and no half letter.
pub fn cut(text: &str, most: usize) -> &str {
    let mut left = most;
    let end = text.char_indices().find(|(_, c)| left.checked_sub(c.len_utf16()).map(|rest| left = rest).is_none());
    end.map_or(text, |(at, _)| &text[..at])
}

/// The same, with � for half a letter at its end: what a text that Dart cut there is written and hashed as.
pub fn start(text: &str, most: usize) -> String {
    let start = cut(text, most);
    let half = if start.len() < text.len() && length(start) < most { "\u{fffd}" } else { "" };
    format!("{start}{half}")
}

pub fn order(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// A text with no gaps around it, and one with none before it.
pub fn trim(text: &str) -> &str {
    text.trim_matches(is_gap)
}
pub fn trim_start(text: &str) -> &str {
    text.trim_start_matches(is_gap)
}

/// What Dart's `trim` takes away: U+0085 too, which is no gap to its `\s` ([`super::is_gap`]).
fn is_gap(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_counted_as_dart_counts() {
        assert_eq!((length("é🚀a"), cut("é🚀a", 2), cut("é🚀a", 3), cut("é🚀a", 9)), (4, "é", "é🚀", "é🚀a"));
        assert_eq!((start("é🚀a", 2), start("é🚀a", 3), start("é", 2)), ("é\u{fffd}".into(), "é🚀".into(), "é".into()));
        assert_eq!(order("🚀", "\u{ff5e}"), Ordering::Less);
        assert_eq!(trim("\u{feff} \u{85}a b\u{3000}\n"), "a b");
    }
}
