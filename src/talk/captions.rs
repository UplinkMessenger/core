//! The four lines a listener sees. A late translation belongs only to the finished line it was requested for.
use crate::time::SECOND;
use std::collections::VecDeque;

struct Line {
    id: u64,
    from: String,
    words: String,
    at: i64,
    shown: Option<String>,
}

#[derive(Default)]
struct Captions {
    next: u64,
    finished: VecDeque<Line>,
    speaking: Vec<Line>,
}

impl Captions {
    fn leave(&mut self) {
        self.finished.clear();
        self.speaking.clear();
    }

    /// Returns the id of a line that may be translated.
    fn put(&mut self, from: &str, words: &str, done: bool, mine: bool, now: i64) -> Option<u64> {
        self.next = self.next.wrapping_add(1);
        let line = Line { id: self.next, from: from.into(), words: words.into(), at: now, shown: None };
        let old = self.speaking.iter().position(|other| other.from == from);
        if !done {
            match old {
                Some(i) => self.speaking[i] = line,
                None => self.speaking.push(line),
            }
            return None;
        }
        if let Some(i) = old {
            self.speaking.remove(i);
        }
        if self.finished.len() == 20 {
            self.finished.pop_front();
        }
        self.finished.push_back(line);
        (!mine).then_some(self.next)
    }

    fn translated(&mut self, id: u64, words: String) -> bool {
        let Some(line) = self.finished.iter_mut().find(|l| l.id == id) else { return false };
        if words == line.words {
            return false;
        }
        line.shown = Some(words);
        true
    }

    fn shown(&self, now: i64) -> Vec<&Line> {
        let recent = self.finished.iter().filter(|line| now.saturating_sub(line.at) < 30 * SECOND);
        let mut last: Vec<_> = recent.chain(&self.speaking).rev().take(4).collect();
        last.reverse();
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updated_speech_keeps_its_position_and_only_finished_lines_expire() {
        let mut lines = Captions::default();
        assert!(lines.put("me", "my line", true, true, 0).is_none());
        let id = lines.put("a", "one", true, false, 5).unwrap();
        assert!(lines.put("a", "two", false, false, 6).is_none());
        lines.put("b", "three", false, false, 7);
        lines.put("a", "two more", false, false, 8);
        assert!(!lines.translated(id, "one".into()));
        assert!(lines.translated(id, "uno".into()));
        let shown = lines.shown(30 * SECOND);
        assert_eq!(shown.len(), 3);
        assert_eq!(shown[0].shown.as_deref(), Some("uno"));
        assert_eq!(shown[1].words, "two more");
        assert_eq!(shown[2].words, "three");
        assert_eq!(lines.shown(30 * SECOND + 5).len(), 2);
    }

    #[test]
    fn a_late_answer_does_not_replace_another_line_with_the_same_words() {
        let mut lines = Captions::default();
        let first = lines.put("a", "hello", true, false, 0).unwrap();
        for now in 1..=20 {
            lines.put("a", "hello", true, false, now);
        }
        assert_eq!(lines.finished.len(), 20);
        assert_eq!(lines.shown(21).len(), 4);
        assert!(!lines.translated(first, "hola".into()));
        let last = lines.put("a", "hello", true, false, 30).unwrap();
        lines.leave();
        lines.put("a", "hello", true, false, 30);
        assert!(!lines.translated(last, "hola".into()));
    }
}
