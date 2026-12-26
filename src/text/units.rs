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

pub fn order(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// A text with no gaps around it.
pub fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_counted_as_dart_counts() {
        assert_eq!((length("é🚀a"), cut("é🚀a", 2), cut("é🚀a", 3), cut("é🚀a", 9)), (4, "é", "é🚀", "é🚀a"));
        assert_eq!(order("🚀", "\u{ff5e}"), Ordering::Less);
        assert_eq!(trim("\u{feff} \u{85}a b\u{3000}\n"), "a b");
    }
}
