//! The questions of the Human check, which someone new answers in a chat before the person sees what they wrote.
//!
//! A chat's questions come from its network and its id. So another device of the account asks the same, and takes one it
//! finds in the chat for its own.
use crate::text::fold;
use crate::{calls, names, wire};

names! {
    /// What a question of the Human check is.
    pub enum CheckKind { Sum, Word, Riddle }
}

wire! {
    pub struct CheckQuestion {
        pub kind: CheckKind,
        pub text: String,
        /// What counts as right, in small letters and digits alone.
        pub answers: Vec<String>,
    }
}

calls! {
    now {
        /// The question for a chat; `tries` wrong answers came before it.
        pub fn check_question(network: &str, chat: &str, tries: u32) -> CheckQuestion {
            question(network, chat, tries)
        }
        /// What is sent, which says that it is automatic. `again`: after a wrong answer.
        pub fn check_words(question: &str, again: bool) -> String {
            if again {
                format!("{MARK}, one more try: {question}")
            } else {
                format!("{MARK} from my messaging app: I see messages from new people once they answer this. {question}")
            }
        }
        /// Whether a reply answers a question.
        pub fn check_passes(question: CheckQuestion, reply: &str) -> bool {
            question.is_answered_by(reply)
        }
    }
}

/// What every check begins with, which is how one is known in a chat.
const MARK: &str = "Automatic check";

const NUMBERS: [&str; 21] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];
const ORDINALS: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];
/// Six words each, none of them twice in one, so that the word asked for is plainly that one.
const SENTENCES: [&str; 8] = [
    "Quiet rivers carry smooth stones downstream",
    "Several orange kites circle windy hills",
    "Bright lanterns guide sleepy sailors home",
    "Curious foxes explore frosty meadows early",
    "Tiny robots polish silver spoons daily",
    "Warm bread fills small kitchens slowly",
    "Purple clouds drift over sandy beaches",
    "Brave turtles cross busy country roads",
];
const RIDDLES: [(&str, &[&str]); 8] = [
    ("What has hands but can't clap?", &["clock", "watch"]),
    ("What has keys but opens no locks?", &["piano", "keyboard"]),
    ("What gets wetter the more it dries?", &["towel"]),
    ("What has a neck but no head?", &["bottle", "shirt", "guitar"]),
    ("What goes up but never comes down?", &["age"]),
    ("What has one eye but can't see?", &["needle"]),
    ("What has teeth but can't bite?", &["comb", "zipper", "saw"]),
    ("What has legs but can't walk?", &["table", "chair"]),
];

fn question(network: &str, chat: &str, tries: u32) -> CheckQuestion {
    let seed =
        format!("{network}:{chat}:{tries}").encode_utf16().fold(0x811c_9dc5_u32, |hash, unit| (hash ^ u32::from(unit)).wrapping_mul(0x0100_0193));
    let mut dice = Dice::of(seed);
    match dice.under(3) {
        0 => {
            let (a, b) = (2 + dice.under(8), 2 + dice.under(8));
            let is_plus = dice.under(2) == 0 || a == b;
            let (high, low) = if is_plus { (a, b) } else { (a.max(b), a.min(b)) };
            let answer = if is_plus { a + b } else { high - low };
            let text = format!("What is {} {} {}? Reply with the number.", NUMBERS[high], if is_plus { "plus" } else { "minus" }, NUMBERS[low]);
            CheckQuestion { kind: CheckKind::Sum, text, answers: vec![answer.to_string()] }
        }
        1 => {
            let sentence = SENTENCES[dice.under(SENTENCES.len())];
            let at = dice.under(ORDINALS.len());
            let word = sentence.split(' ').nth(at).unwrap_or_default().to_lowercase();
            CheckQuestion {
                kind: CheckKind::Word,
                text: format!("Reply with the {} word of this sentence: \"{sentence}.\"", ORDINALS[at]),
                answers: vec![word],
            }
        }
        _ => {
            let (riddle, answers) = RIDDLES[dice.under(RIDDLES.len())];
            CheckQuestion {
                kind: CheckKind::Riddle,
                text: format!("{riddle} Reply in a word."),
                answers: answers.iter().map(|it| (*it).into()).collect(),
            }
        }
    }
}

/// The numbers Dart's own generator gives for a seed, by which every device there is chooses its questions.
struct Dice(u64);

impl Dice {
    fn of(seed: u32) -> Self {
        let mut n = u64::from(seed);
        n = (!n).wrapping_add(n << 21);
        n ^= n >> 24;
        n = n.wrapping_mul(265);
        n ^= n >> 14;
        n = n.wrapping_mul(21);
        n ^= n >> 28;
        n = n.wrapping_add(n << 31);
        let mut it = Self(if n == 0 { 0x5a17 } else { n });
        for _ in 0..4 {
            it.next();
        }
        it
    }
    fn next(&mut self) -> u32 {
        self.0 = 0xffff_da61_u64.wrapping_mul(self.0 & 0xffff_ffff).wrapping_add(self.0 >> 32);
        self.0 as u32
    }
    /// One of `0..most`. A number from the uneven end of what there is, which comes up once in millions, is thrown again.
    fn under(&mut self, most: usize) -> usize {
        let most = most as u64;
        loop {
            let it = u64::from(self.next());
            if it - it % most + most <= 1 << 32 {
                return (it % most) as usize;
            }
        }
    }
}

impl CheckQuestion {
    /// Whether a reply answers it. A short one with the right word in it does ("it's 12", "A clock!"). A long one doesn't,
    /// nor one with every number in it.
    fn is_answered_by(&self, reply: &str) -> bool {
        let words = plain_words(reply);
        if self.kind == CheckKind::Sum {
            let mut numbers = words.iter().filter(|it| it.bytes().all(|c| c.is_ascii_digit()));
            let only = numbers.next().filter(|_| numbers.next().is_none());
            return words.len() <= 6 && only.is_some_and(|it| self.answers.contains(it));
        }
        // A word in the plural counts as the word.
        let is_right = |word: &str| self.answers.iter().any(|it| word == it || (word.len() > 3 && word.strip_suffix('s') == Some(it)));
        words.len() <= if self.kind == CheckKind::Word { 5 } else { 8 } && words.iter().any(|it| is_right(it))
    }
}

/// The words of a text to compare: small letters and digits alone, with a number's name as its digits.
pub fn plain_words(text: &str) -> Vec<String> {
    let text: String = fold(text).filter(|c| *c != '\'').collect();
    let words = text.split(|c: char| !matches!(c, 'a'..='z' | '0'..='9')).filter(|it| !it.is_empty());
    words.map(|it| NUMBERS.iter().position(|name| *name == it).map_or(it.into(), |n| n.to_string())).collect()
}
