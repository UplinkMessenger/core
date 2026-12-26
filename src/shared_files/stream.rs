//! Byte ranges for the player, on-disk slots for plain chunks and the relay reads that supply them.
use super::{TAG, chunks};
use crate::text::units;
use std::collections::BTreeMap;

/// The first range only. Both ends are inclusive, as in Content-Range.
fn range(header: &str, size: i64) -> Option<(i64, i64)> {
    if size <= 0 {
        return None;
    }
    let after = units::trim_start(header).strip_prefix("bytes")?;
    let rest = units::trim_start(after).strip_prefix('=')?;
    let (requested, more) = rest.split_once(',').unwrap_or((rest, ""));
    if more.contains(['\r', '\n', '\u{2028}', '\u{2029}']) {
        return None;
    }
    let (first, last) = requested.split_once('-')?;
    let (first, last) = (units::trim(first), units::trim(last));
    let number = |s: &str| if s.bytes().all(|b| b.is_ascii_digit()) { s.parse::<i64>().ok() } else { None };
    if first.is_empty() {
        let n = number(last)?;
        return (n > 0).then_some(((size - n).max(0), size - 1));
    }
    let start = number(first)?;
    let end = if last.is_empty() { size - 1 } else { number(last)?.min(size - 1) };
    (start <= end).then_some((start, end))
}

struct Partial {
    size: i64,
    chunk: i64,
    count: i64,
    slots: BTreeMap<i64, i32>,
    next: i64,
    bytes: i64,
}

impl Partial {
    fn new(size: i64, chunk: i64) -> Option<Self> {
        if size < 0 || chunk <= 0 {
            return None;
        }
        let count = chunks(size, chunk);
        if count > i64::from(i32::MAX) {
            return None;
        }
        size.checked_add(count * TAG)?;
        Some(Self { size, chunk, count, slots: BTreeMap::new(), next: 0, bytes: 0 })
    }

    fn length(&self, i: i64) -> i64 {
        self.chunk.min(self.size - self.chunk * i)
    }

    /// The index has one little-endian signed word per logical chunk. A short last chunk can occupy any slot.
    fn resume(&mut self, index: &[u8], data: i64) -> bool {
        self.slots.clear();
        self.next = 0;
        self.bytes = 0;
        if index.len() as i64 != self.count * 4 || data < 0 {
            return false;
        }
        for (i, word) in index.chunks_exact(4).enumerate() {
            let slot = i32::from_le_bytes(word.try_into().unwrap());
            let i = i as i64;
            let length = self.length(i);
            if slot >= 0 && i64::from(slot).checked_mul(self.chunk).is_some_and(|start| start <= data - length) {
                self.slots.insert(i, slot);
                self.next = self.next.max(i64::from(slot) + 1);
                self.bytes += length;
            }
        }
        true
    }

    /// Byte intervals, ending just past the last byte, for the player's scrubber.
    fn held(&self) -> Vec<(i64, i64)> {
        let mut spans: Vec<(i64, i64)> = vec![];
        if self.size == 0 {
            return spans;
        }
        for &i in self.slots.keys() {
            let start = i * self.chunk;
            let end = start + self.length(i);
            if let Some(last) = spans.last_mut() && last.1 == start {
                last.1 = end;
            } else {
                spans.push((start, end));
            }
        }
        spans
    }

    /// One contiguous write. The caller writes the data and then the index words under the file lock.
    fn write(&self, first: i64, last: i64) -> Option<Write> {
        if first < 0 || first > last || last >= self.count {
            return None;
        }
        let start = (first..=last).find(|i| !self.slots.contains_key(i))?;
        let end = self.slots.range(start..=last).next().map_or(last, |(&next, _)| next - 1);
        let slot = i32::try_from(self.next).ok()?;
        i32::try_from(self.next + end - start).ok()?;
        let offset = self.next.checked_mul(self.chunk)?;
        let length = (end - start) * self.chunk + self.length(end);
        offset.checked_add(length)?;
        Some(Write { first: start, last: end, slot, offset, length })
    }

    fn written(&mut self, plan: &Write) -> bool {
        if self.next != i64::from(plan.slot) || self.slots.range(plan.first..=plan.last).next().is_some() {
            return false;
        }
        for i in plan.first..=plan.last {
            self.slots.insert(i, self.next as i32);
            self.next += 1;
        }
        self.bytes += plan.length;
        true
    }

    fn sealed(&self, first: i64, last: i64) -> (i64, i64) {
        let start = first * self.chunk + first * TAG;
        let end = last * self.chunk + self.length(last) + (last + 1) * TAG;
        (start, end - 1)
    }
}

struct Write {
    first: i64,
    last: i64,
    slot: i32,
    offset: i64,
    length: i64,
}

impl Write {
    fn words(&self) -> Vec<u8> {
        (0..=self.last - self.first).flat_map(|n| (self.slot + n as i32).to_le_bytes()).collect()
    }
}

struct Run {
    first: i64,
    last: i64,
    waiters: usize,
}

struct Reads {
    next: u64,
    runs: BTreeMap<u64, Run>,
    lot: i64,
    window: i64,
}

#[derive(Debug, Eq, PartialEq)]
enum Need {
    Here,
    Waiting(u64),
    Fetch(u64, i64, i64),
}

impl Reads {
    fn new(lot: i64, ahead: i64, file: &Partial) -> Self {
        Self { next: 0, runs: BTreeMap::new(), lot: lot.clamp(1, file.count), window: (ahead / file.chunk).clamp(1, file.count) }
    }

    fn need(&mut self, file: &Partial, first: i64, through: i64, foreground: bool) -> Option<Need> {
        if !(0..file.count).contains(&first) {
            return None;
        }
        if file.slots.contains_key(&first) {
            return Some(Need::Here);
        }
        let mut last = through.max(first).min(file.count - 1).min(first + self.lot - 1);
        for (&id, run) in &mut self.runs {
            if (run.first..=run.last).contains(&first) {
                run.waiters += usize::from(foreground);
                return Some(Need::Waiting(id));
            }
            if run.first > first {
                last = last.min(run.first - 1);
            }
        }
        if let Some((&here, _)) = file.slots.range(first..=last).next() {
            last = here - 1;
        }
        let (a, b) = file.sealed(first, last);
        self.next = self.next.wrapping_add(1);
        self.runs.insert(self.next, Run { first, last, waiters: usize::from(foreground) });
        Some(Need::Fetch(self.next, a, b))
    }

    fn ahead(&mut self, file: &Partial, from: i64, probe: Option<i64>) -> Vec<Need> {
        if !(0..file.count).contains(&from) {
            return Vec::new();
        }
        let cap = match probe {
            Some(0) => self.lot,
            Some(_) => self.lot.min(4),
            None => self.window,
        };
        let until = (from + cap.min(self.window) - 1).min(file.count - 1);
        let mut reads = vec![];
        let mut i = from;
        while i <= until {
            match self.need(file, i, until, false) {
                Some(Need::Fetch(id, start, end)) => {
                    reads.push(Need::Fetch(id, start, end));
                    i = self.runs[&id].last + 1;
                }
                Some(Need::Waiting(id)) => i = self.runs[&id].last + 1,
                Some(Need::Here) => i += 1,
                None => break,
            }
        }
        reads
    }

    fn seek(&mut self, target: i64, saving_whole: bool) -> Vec<u64> {
        let mut cancel = vec![];
        if saving_whole {
            return cancel;
        }
        let low = target.saturating_sub(2).max(0);
        let high = target.saturating_add(self.window.max(self.lot));
        self.runs.retain(|&id, run| {
            if run.waiters == 0 && (run.last < low || run.first > high) {
                cancel.push(id);
                return false;
            }
            true
        });
        cancel
    }

    /// A cancelled request may finish after a replacement request for the same chunk.
    fn finished(&mut self, id: u64) -> Option<Run> {
        self.runs.remove(&id)
    }
}

#[cfg(test)]
mod tests;
