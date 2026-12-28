//! A merged timeline suggests a destination while the box is empty. Writing,
//! attaching or picking a particular message binds the entire draft to one
//! member and one account. Never look for the next available writer on failure.
use crate::linked::merged::{merged_address, merged_key};
use crate::open_chat::draft::DraftPlace;
use crate::text::format::{plain, web_links};
use crate::{calls, names, wire};
use std::collections::{HashMap, HashSet};

names! {
    pub enum LinkedDelivery { Offline, Changed, Direct, Edit, Reply, Quote }
    pub enum LinkedMediaFilter { All, Files, Links, Pdf, Photos, Videos, Audio }
    pub enum LinkedPeriod { All, Today, Week, Month }
    pub enum LinkedHighlightKind { Question, Decision, File }
}

wire! {
    /// The account includes the local user and, for Uplink, the recipient's
    /// stable identity. The person's address alone can be reused.
    pub struct LinkedEndpoint {
        pub person: String,
        pub address: String,
        pub place: DraftPlace,
    }
    /// Only messages visible in the open conversation are supplied. File
    /// indexes refer to their own row, never to a service-wide file number.
    pub struct LinkedSharedRow {
        pub address: String,
        pub sender: String,
        pub text: String,
        pub files: Vec<String>,
        pub kinds: Vec<String>,
        /// Local calendar day, measured from 1970-01-01. No timezone arithmetic on durations.
        pub day: i64,
    }
    pub struct LinkedSharedFilter {
        pub address: Option<String>,
        pub sender: Option<String>,
        pub media: LinkedMediaFilter,
        pub period: LinkedPeriod,
        pub today: i64,
    }
    pub struct LinkedSharedItem {
        pub row: u32,
        pub file: Option<u32>,
        pub title: String,
    }
    /// Each service counts its own messages. The merged unread total would
    /// attribute old messages to a busy conversation on another service.
    pub struct LinkedUnreadSource {
        pub address: String,
        pub unread: u32,
        pub through: i64,
    }
    pub struct LinkedUnreadLine {
        pub address: String,
        pub at: i64,
        pub mine: bool,
    }
    pub struct LinkedHighlightLine {
        pub address: String,
        pub id: String,
        pub reply: Option<String>,
        pub mine: bool,
        pub unread: bool,
        pub text: String,
        pub files: Vec<String>,
    }
    pub struct LinkedHighlight {
        pub row: u32,
        pub kind: LinkedHighlightKind,
        pub title: String,
        pub files: Vec<String>,
    }
}

calls! {
    now {
        /// A deliberate reply or edit picks its source. A malformed key must
        /// never turn into a message to the currently suggested account.
        pub fn linked_draft_address(held: Option<&str>, newest: Option<&str>, source: Option<&str>) -> Option<String> {
            if let Some(key) = source {
                return merged_key(key).filter(|k| !k.id.is_empty()).map(|k| k.address);
            }
            held.or(newest).map(str::to_owned)
        }

        /// Called again at dispatch. The caller resolves only the bound
        /// member among the person's currently visible and writable chats.
        pub fn linked_delivery(
            held: LinkedEndpoint, current: Option<LinkedEndpoint>, source: Option<&str>, editing: bool, native: bool,
        ) -> LinkedDelivery {
            use LinkedDelivery::*;
            let Some(current) = current else { return Offline };
            if held != current || held.person.is_empty() {
                return Changed;
            }
            let Some(member) = merged_address(&held.address, held.place.network == "uplink") else { return Changed };
            if member.chat != held.place.chat || member.via != held.place.network {
                return Changed;
            }
            let Some(key) = source else { return if editing { Changed } else { Direct } };
            if !merged_key(key).is_some_and(|it| it.address == held.address && !it.id.is_empty()) {
                return Changed;
            }
            if editing { Edit } else if native { Reply } else { Quote }
        }

        /// Search private, already visible rows in memory. Spoiler text
        /// must not turn into a discoverable URL. No URL is visited here.
        pub fn linked_shared_items(rows: Vec<LinkedSharedRow>, filter: LinkedSharedFilter, search: &str) -> Vec<LinkedSharedItem> {
            let search = search.to_lowercase();
            let query = SharedQuery::read(&search, filter.today);
            let mut found = Vec::new();
            for (index, line) in rows.into_iter().enumerate().rev() {
                if !query.matches(&line, &filter) {
                    continue;
                }
                let row = index as u32;
                let text = plain(&line.text);
                let context = format!("{} {}", line.sender, text).to_lowercase();
                for (i, title) in line.files.into_iter().enumerate() {
                    let kind = line.kinds.get(i).map_or("file", String::as_str);
                    if query.item(filter.media, kind, &title, &context) {
                        found.push(LinkedSharedItem { row, file: Some(i as u32), title });
                    }
                }
                for link in web_links(&text) {
                    if query.item(filter.media, "link", &link.address, &context) {
                        found.push(LinkedSharedItem { row, file: None, title: link.address });
                    }
                }
            }
            found
        }

        /// Capture before read receipts. Include non-durable incoming rows
        /// in the count but never send their contents to the catch-up view.
        pub fn linked_unread(rows: Vec<LinkedUnreadLine>, sources: Vec<LinkedUnreadSource>) -> Vec<u32> {
            let mut counts: HashMap<_, _> = sources.into_iter().map(|s| (s.address, (s.unread, s.through))).collect();
            let mut found = Vec::new();
            for (index, line) in rows.into_iter().enumerate().rev() {
                let Some((count, through)) = counts.get_mut(&line.address) else { continue };
                if !line.mine && line.at <= *through && *count > 0 {
                    *count -= 1;
                    found.push(index as u32);
                }
            }
            found
        }

        /// Only an answer on the same source can resolve a question.
        /// Keep decisions and attachments even when the message was answered.
        pub fn linked_highlights(rows: Vec<LinkedHighlightLine>, address: Option<&str>) -> Vec<LinkedHighlight> {
            highlights(rows, address)
        }

        /// Never lift another message's selection, formatting controls or
        /// hidden spoiler text into the plaintext preview.
        pub fn linked_excerpt(words: &str, selection: &str) -> Option<String> {
            let selection = selection.trim();
            if selection.is_empty() || selection.contains('▒') || !plain(words).contains(selection) {
                return None;
            }
            Some(selection.to_owned())
        }
        pub fn linked_quoted_text(excerpt: &str, answer: &str) -> String {
            let mut quoted = String::new();
            for line in excerpt.lines() {
                quoted.push_str("> ");
                quoted.push_str(line);
                quoted.push('\n');
            }
            quoted.push_str(answer);
            quoted
        }
    }
}

#[derive(Default)]
struct SharedQuery<'a> {
    senders: Vec<&'a str>,
    kind: Option<&'a str>,
    before: Option<i64>,
    after: Option<i64>,
    on: Option<i64>,
    terms: Vec<&'a str>,
}

/// Last occurrence of a named day, including today, or an exact local date.
fn search_day(word: &str, today: i64) -> Option<i64> {
    let weekdays = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
    if let Some(day) = weekdays.iter().position(|name| *name == word) {
        return Some(today - (today + 3 - day as i64).rem_euclid(7));
    }
    if word == "today" {
        return Some(today);
    }
    if word == "yesterday" {
        return Some(today - 1);
    }
    if word.len() != 10 || !word.is_ascii() {
        return None;
    }
    let mut parts = word.split('-');
    let mut next = || parts.next()?.parse::<i64>().ok();
    let day = crate::time::day_number(next()?, next()?, next()?);
    (crate::time::day(day.checked_mul(crate::time::DAY)?) == word).then_some(day)
}

impl<'a> SharedQuery<'a> {
    fn read(search: &'a str, today: i64) -> Self {
        let mut query = Self::default();
        let mut words = search.split_whitespace().peekable();
        while let Some(word) = words.next() {
            let (operator, value) = word.split_once(':').unwrap_or((word, ""));
            let dated = matches!(operator, "on" | "before" | "after");
            if dated {
                let date = if value.is_empty() { words.peek().copied() } else { Some(value) };
                if let Some(day) = date.and_then(|date| search_day(date, today)) {
                    if value.is_empty() {
                        words.next();
                    }
                    match operator {
                        "before" => query.before = Some(day),
                        "after" => query.after = Some(day),
                        _ => query.on = Some(day),
                    }
                    continue;
                }
            }
            match (operator, value) {
                ("from", name) if !name.is_empty() => query.senders.push(name),
                ("type" | "has", kind) if !kind.is_empty() => query.kind = Some(kind),
                _ => query.terms.push(word),
            }
        }
        // "the PDF Maya sent before Friday" finds the same attachments as
        // "from:Maya type:pdf before:friday". Keep ordinary searches literal.
        let terms = query.terms.strip_prefix(&["the"]).unwrap_or(&query.terms);
        if let ["pdf" | "photo" | "video" | "file" | "link", _, .., "sent"] = terms {
            query.kind = Some(terms[0]);
            query.senders.extend_from_slice(&terms[1..terms.len() - 1]);
            query.terms.clear();
        }
        query
    }

    fn matches(&self, line: &LinkedSharedRow, filter: &LinkedSharedFilter) -> bool {
        let day = line.day;
        let by_date = match filter.period {
            LinkedPeriod::All => true,
            LinkedPeriod::Today => day == filter.today,
            LinkedPeriod::Week => (0..7).contains(&(filter.today - day)),
            LinkedPeriod::Month => (0..30).contains(&(filter.today - day)),
        };
        by_date
            && self.before.is_none_or(|d| day < d)
            && self.after.is_none_or(|d| day > d)
            && self.on.is_none_or(|d| day == d)
            && filter.address.as_ref().is_none_or(|a| a == &line.address)
            && filter.sender.as_ref().is_none_or(|s| s == &line.sender)
            && self.senders.iter().all(|&s| line.sender.to_lowercase().contains(s))
    }

    fn item(&self, filter: LinkedMediaFilter, kind: &str, title: &str, context: &str) -> bool {
        let title = title.to_lowercase();
        let link = kind == "link";
        let extension = title.rsplit_once('.').map_or("", |(_, suffix)| suffix);
        let is = |what: &str| match what {
            "file" => !link,
            "image" | "photo" => kind == "photo",
            _ => what == kind || !link && what == extension,
        };
        let allowed = match filter {
            LinkedMediaFilter::All => true,
            LinkedMediaFilter::Files => !link,
            LinkedMediaFilter::Links => link,
            LinkedMediaFilter::Pdf => is("pdf"),
            LinkedMediaFilter::Photos => is("photo"),
            LinkedMediaFilter::Videos => is("video"),
            LinkedMediaFilter::Audio => is("audio"),
        };
        allowed && self.kind.is_none_or(is) && self.terms.iter().all(|&term| context.contains(term) || title.contains(term))
    }
}

fn highlights(rows: Vec<LinkedHighlightLine>, address: Option<&str>) -> Vec<LinkedHighlight> {
    use crate::open_chat::words::{answer_quote, read_answer};
    use LinkedHighlightKind::*;
    let mut replies = HashSet::new();
    let mut quotes = HashSet::new();
    let mut out = Vec::new();
    for (index, row) in rows.into_iter().enumerate().rev() {
        if address.is_some_and(|a| a != row.address) {
            continue;
        }
        // Parse the native fallback before rendering: plain() replaces a
        // leading "> " with a visual bar, losing the answer marker.
        let answer = read_answer(&row.text);
        if row.mine {
            if let Some(id) = row.reply {
                replies.insert((row.address, id));
            } else if let Some(quoted) = answer {
                quotes.insert((row.address, plain(quoted.quote)));
            }
            continue;
        }
        let replied =
            replies.remove(&(row.address.clone(), row.id)) || (!quotes.is_empty() && quotes.remove(&(row.address, plain(&answer_quote(&row.text)))));
        if !row.unread {
            continue;
        }
        // Mask the complete message first, including spoilers spanning the
        // quote boundary, then skip quoted lines when classifying the reply.
        let text = plain(&row.text);
        let quoted = if answer.is_some() { row.text.lines().take_while(|s| s.starts_with("> ")).count() } else { 0 };
        let words = text.splitn(quoted + 1, '\n').nth(quoted).unwrap_or_default().trim();
        let question = words.contains(['?', '？', '؟']);
        let folded = words.to_lowercase();
        let decision = ["agreed", "we agreed", "we decided", "decided", "decision", "confirmed", "approved", "we settled on", "let's go with"]
            .iter()
            .any(|&prefix| folded.strip_prefix(prefix).is_some_and(|s| s.is_empty() || s.starts_with([' ', ':', '.', '!', ','])));
        let kind = if question && !replied {
            Question
        } else if !question && decision {
            Decision
        } else if !row.files.is_empty() {
            File
        } else {
            continue;
        };
        out.push(LinkedHighlight { row: index as u32, kind, title: words.to_owned(), files: row.files });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal() -> LinkedEndpoint {
        LinkedEndpoint {
            person: "maya".into(),
            address: "signal:7".into(),
            place: DraftPlace { network: "signal".into(), account: "work".into(), epoch: 1, chat: "7".into(), target: None, destination: None },
        }
    }

    #[test]
    fn arrivals_suggest_only_for_empty_drafts() {
        let newer = Some("telegram:8");
        let held = Some("signal:7");
        assert_eq!(linked_draft_address(None, newer, None).as_deref(), newer);
        assert_eq!(linked_draft_address(held, newer, None).as_deref(), held);
        assert_eq!(linked_draft_address(newer, newer, Some("signal:7\x1e1")).as_deref(), held);
        assert!(linked_draft_address(held, newer, Some("invalid")).is_none());
    }

    #[test]
    fn replies_and_edits_are_account_and_message_bound() {
        use LinkedDelivery::*;
        let key = Some("signal:7\x1e1");
        let route = |now, source, edit, native| linked_delivery(signal(), now, source, edit, native);
        assert_eq!(route(None, key, false, true), Offline);
        assert_eq!(route(Some(signal()), None, false, false), Direct);
        assert_eq!(route(Some(signal()), key, false, true), Reply);
        assert_eq!(route(Some(signal()), key, false, false), Quote);
        assert_eq!(route(Some(signal()), key, true, false), Edit);
        assert_eq!(route(Some(signal()), None, true, true), Changed);
        assert_eq!(route(Some(signal()), Some("telegram:8\x1e1"), false, true), Changed);
        let mut other = signal();
        other.place.account = "home".into();
        assert_eq!(route(Some(other), key, true, true), Changed);
        let mut logged_back_in = signal();
        logged_back_in.place.epoch += 1;
        assert_eq!(route(Some(logged_back_in), None, false, true), Changed);
    }

    #[test]
    fn shared_items_keep_their_original_row_and_source() {
        let rows = vec![
            LinkedSharedRow {
                address: "signal:7".into(),
                sender: "Maya".into(),
                text: String::new(),
                files: vec!["Stage.pdf".into()],
                kinds: vec![],
                day: 0,
            },
            LinkedSharedRow {
                address: "telegram:8".into(),
                sender: "Jo".into(),
                text: "https://example.org".into(),
                files: vec![],
                kinds: vec![],
                day: 2,
            },
        ];
        let found = linked_shared_items(rows.clone(), all(), "");
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].row, found[0].file), (1, None));
        let on = |name: &str| LinkedSharedFilter { address: Some(name.into()), ..all() };
        assert_eq!(linked_shared_items(rows.clone(), on("signal:7"), "PDF"), found[1..]);
        assert!(linked_shared_items(rows.clone(), on("telegram:8"), "Maya").is_empty());
        for query in ["from:maya before:1970-01-02 type:pdf", "The PDF Maya sent before Friday", "on:1970-01-01"] {
            assert_eq!(linked_shared_items(rows.clone(), all(), query), found[1..]);
        }
        assert!(linked_shared_items(rows.clone(), all(), "from:Jo type:pdf").is_empty());
        assert!(linked_shared_items(rows.clone(), all(), "The PDF Stage sent before Friday").is_empty());
        assert!(linked_shared_items(rows.clone(), all(), "from:maya before:1970-01-01").is_empty());
        assert_eq!(linked_shared_items(rows, LinkedSharedFilter { period: LinkedPeriod::Today, ..all() }, ""), found[..1]);
    }

    fn all() -> LinkedSharedFilter {
        LinkedSharedFilter { address: None, sender: None, media: LinkedMediaFilter::All, period: LinkedPeriod::All, today: 2 }
    }

    #[test]
    fn hidden_words_are_not_searchable_links() {
        let row = LinkedSharedRow {
            address: "signal:7".into(),
            sender: "Maya".into(),
            text: "||https://example.org/hidden||".into(),
            files: vec![],
            kinds: vec![],
            day: 0,
        };
        assert!(linked_shared_items(vec![row], all(), "").is_empty());
        assert!(linked_excerpt("visible ||secret||", "secret").is_none());
        assert_eq!(linked_excerpt("a\nb\nc", " b\nc ").as_deref(), Some("b\nc"));
        assert_eq!(linked_quoted_text("b\nc", "yes"), "> b\n> c\nyes");
    }

    #[test]
    fn unread_counts_do_not_cross_sources_or_include_later_arrivals() {
        let lines = [("a", false), ("b", false), ("b", false), ("a", true), ("a", false)];
        let rows = lines.iter().enumerate().map(|(at, &(name, mine))| LinkedUnreadLine { address: name.into(), mine, at: at as i64 }).collect();
        let sources = ["a", "b"].map(|name| LinkedUnreadSource { address: name.into(), unread: 1, through: 3 });
        assert_eq!(linked_unread(rows, sources.to_vec()), [2, 0]);
    }

    #[test]
    fn only_an_answer_to_this_question_on_this_source_resolves_it() {
        let row = |name: &str, text: &str| LinkedHighlightLine {
            address: name.into(),
            id: "1".into(),
            mine: false,
            reply: None,
            text: text.into(),
            files: vec![],
            unread: true,
        };
        let rows = vec![
            row("a", "Pick me up?"),
            row("b", "Where？"),
            LinkedHighlightLine { mine: true, reply: Some("1".into()), ..row("a", "Yes") },
            row("b", "We decided on Friday."),
            LinkedHighlightLine { files: vec!["floor.pdf".into()], ..row("b", "") },
            LinkedHighlightLine { unread: false, ..row("b", "Old?") },
            row("a", "||Is this hidden?||"),
            row("a", "Still coming?"),
            LinkedHighlightLine { mine: true, ..row("a", "> Still coming?\nYes") },
            row("a", "> Earlier?\n> Again?\nNo"),
        ];
        assert!(linked_highlights(rows.clone(), Some("a")).is_empty());
        let found = linked_highlights(rows, None);
        assert_eq!(found.iter().map(|m| m.row).collect::<Vec<_>>(), [4, 3, 1]);
        assert_eq!(found[0].files, ["floor.pdf"]);
        assert_eq!(found[1].kind, LinkedHighlightKind::Decision);
        assert_eq!(found[2].kind, LinkedHighlightKind::Question);
    }
}
