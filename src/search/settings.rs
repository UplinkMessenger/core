//! Finds a setting by the beginnings of the words said of it.
use super::query::folded;
use crate::text::units;

/// A section of the settings, or a setting on its page, ready to be found.
pub struct Setting {
    name: String,
    name_words: Vec<String>,
    words: Vec<String>,
    /// Whether it has the name of the page it is on, which that name finds instead.
    is_named_as_page: bool,
}

impl Setting {
    /// `text` is all it is found by, its name too.
    pub fn new(name: &str, text: &str, is_named_as_page: bool) -> Self {
        Self { name: folded(name), name_words: words(name), words: words(text), is_named_as_page }
    }
}

/// The places of the `most` that answer best: the one named so, those whose name begins so, those with every word in their
/// name, and the rest.
pub fn find(all: &[Setting], typed: &str, most: usize) -> Vec<usize> {
    let (wanted, query) = (words(typed), folded(units::trim(typed)));
    let mut found = [const { Vec::new() }; 4];
    for (at, it) in all.iter().enumerate() {
        let in_name = begin(&wanted, &it.name_words);
        if !begin(&wanted, &it.words) || it.is_named_as_page && in_name {
            continue;
        }
        let how = if it.name == query {
            0
        } else if it.name.starts_with(&query) {
            1
        } else if in_name {
            2
        } else {
            3
        };
        found[how].push(at);
    }
    found.into_iter().flatten().take(most).collect()
}

/// Whether every word of what was typed begins a word of a text, as on a settings page that is searched itself.
pub fn answers(typed: &str, text: &str) -> bool {
    begin(&words(typed), &words(text))
}

fn begin(wanted: &[String], words: &[String]) -> bool {
    !wanted.is_empty() && wanted.iter().all(|it| words.iter().any(|word| word.starts_with(it)))
}

/// Letters and numbers make words, and all else is between them.
fn words(text: &str) -> Vec<String> {
    let text = folded(text);
    text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(Into::into).collect()
}
