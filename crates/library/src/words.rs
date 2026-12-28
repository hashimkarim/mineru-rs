//! How text is divided into the words of the search index: the port of
//! `core/fts.py` and, for Chinese, of jieba (MIT).

use std::io::Read;
use std::sync::LazyLock;

use flate2::read::DeflateDecoder;
use pyext::{category, is_alnum};
use unicode_normalization::UnicodeNormalization;

/// What stands between two words in the index.
pub const BREAK: char = '\x1f';

/// Words with their numbers, and how likely each letter is at each place in
/// a word: at its start, in it, at its end, or alone.
struct Words {
    /// All words one after the other, sorted.
    text: String,
    /// Where each starts, and how often it occurs.
    words: Vec<(u32, u32)>,
    total: f64,
    start: [f64; 4],
    change: [[f64; 4]; 4],
    letters: Vec<(char, [f64; 4])>,
}

/// So unlikely is what never occurs.
const NEVER: f64 = -3.14e100;

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    let data = include_bytes!("../assets/words.zz");
    let mut text = String::with_capacity(data[..4].iter().rev().fold(0, |size, byte| size << 8 | *byte as usize));
    DeflateDecoder::new(&data[4..]).read_to_string(&mut text).expect("the table of words is whole");
    let mut lines = text.lines();
    let mut next = || lines.next().expect("the table of words is whole");
    let four = |line: &str, by: &str| {
        let mut out = [NEVER; 4];
        for (value, text) in out.iter_mut().zip(line.split(by)).filter(|(_, text)| !text.is_empty()) {
            *value = text.parse().expect("a number");
        }
        out
    };
    let total = next().parse().expect("a number");
    let start = four(next(), ", ");
    let change = std::array::from_fn(|_| four(next(), ", "));
    let letters = (0..next().parse().expect("a number")).map(|_| {
        let (letter, rest) = next().split_once('\t').expect("a letter");
        (letter.chars().next().expect("a letter"), four(rest, "\t"))
    });
    let letters = letters.collect();
    let mut out = Words { text: String::new(), words: Vec::new(), total, start, change, letters };
    for line in lines {
        let (word, count) = line.split_once('\t').expect("a word");
        out.words.push((out.text.len() as u32, count.parse().expect("a number")));
        out.text.push_str(word);
    }
    out.text.shrink_to_fit();
    out
});

impl Words {
    fn word(&self, number: usize) -> &str {
        let end = self.words.get(number + 1).map_or(self.text.len(), |(at, _)| *at as usize);
        &self.text[self.words[number].0 as usize..end]
    }

    /// The first word from `from` on that is not before `text`.
    fn find(&self, text: &str) -> usize {
        let (mut low, mut high) = (0, self.words.len());
        while low < high {
            let middle = (low + high) / 2;
            if self.word(middle) < text { low = middle + 1 } else { high = middle }
        }
        low
    }

    /// How often a word occurs, or `None` if none even starts so.
    fn count(&self, text: &str) -> Option<u32> {
        let number = self.find(text);
        let found = (number < self.words.len()).then(|| self.word(number)).filter(|word| word.starts_with(text))?;
        Some(if found == text { self.words[number].1 } else { 0 })
    }

    fn likelihoods(&self, letter: char) -> [f64; 4] {
        self.letters.binary_search_by_key(&letter, |(letter, _)| *letter).map_or([NEVER; 4], |at| self.letters[at].1)
    }

    /// Divides letters that form no known word.
    fn guess(&self, text: &[char], out: &mut Vec<String>) {
        /// The places in the order of their names, which decides between two
        /// that are as likely.
        const NAMES: [u8; 4] = *b"BMES";
        const BEFORE: [[usize; 2]; 4] = [[2, 3], [1, 0], [0, 1], [3, 2]];
        let better = |a: &(f64, usize), b: &(f64, usize)| a.0.total_cmp(&b.0).then(NAMES[a.1].cmp(&NAMES[b.1]));
        let first = self.likelihoods(text[0]);
        let mut last: [f64; 4] = std::array::from_fn(|place| self.start[place] + first[place]);
        let mut from = Vec::with_capacity(text.len());
        for letter in &text[1..] {
            let likely = self.likelihoods(*letter);
            let best: [(f64, usize); 4] = std::array::from_fn(|place| {
                let ways = BEFORE[place].map(|old| (last[old] + self.change[old][place] + likely[place], old));
                ways.into_iter().max_by(better).expect("two ways")
            });
            last = best.map(|(value, _)| value);
            from.push(best.map(|(_, old)| old));
        }
        let mut place = [(last[2], 2), (last[3], 3)].into_iter().max_by(better).expect("two ways").1;
        let mut places = vec![place];
        for from in from.iter().rev() {
            place = from[place];
            places.push(place);
        }
        places.reverse();
        let (mut begin, mut next) = (0, 0);
        for (at, place) in places.into_iter().enumerate() {
            match place {
                0 => begin = at,
                2 => {
                    out.push(text[begin..=at].iter().collect());
                    next = at + 1;
                }
                3 => {
                    out.push(text[at].into());
                    next = at + 1;
                }
                _ => {}
            }
        }
        if next < text.len() {
            out.push(text[next..].iter().collect());
        }
    }

    /// Divides Chinese letters: the way that is likeliest, and guesses where
    /// no word is known.
    fn cut(&self, text: &[char], out: &mut Vec<String>) {
        let log_total = self.total.ln();
        let whole: String = text.iter().collect();
        let mut starts: Vec<usize> = whole.char_indices().map(|(at, _)| at).collect();
        starts.push(whole.len());
        let count = |from: usize, to: usize| self.count(&whole[starts[from]..starts[to]]);
        // The best way from each letter on, and where its first word ends.
        let mut ways = vec![(0.0, 0); text.len() + 1];
        for from in (0..text.len()).rev() {
            let mut best: Option<(f64, usize)> = None;
            let mut try_word = |end: usize, count: u32| {
                let value = f64::from(count.max(1)).ln() - log_total + ways[end].0;
                // The longer one of two that are as likely.
                if best.is_none_or(|best| value >= best.0) {
                    best = Some((value, end));
                }
            };
            let mut has_any = false;
            for end in from + 1..=text.len() {
                let Some(count) = count(from, end) else { break };
                if count > 0 {
                    has_any = true;
                    try_word(end, count);
                }
            }
            if !has_any {
                try_word(from + 1, 0);
            }
            ways[from] = best.expect("one way");
        }
        let mut alone = 0;
        let mut at = 0;
        while at <= text.len() {
            let end = if at < text.len() { ways[at].1 } else { at + 1 };
            if end - at > 1 || at == text.len() {
                let letters = &text[alone..at];
                if letters.len() == 1 || !letters.is_empty() && count(alone, at).is_some_and(|count| count > 0) {
                    out.extend(letters.iter().map(char::to_string));
                } else if !letters.is_empty() {
                    self.guess(letters, out);
                }
                if at < text.len() {
                    out.push(text[at..end].iter().collect());
                }
                alone = end;
            }
            at = end;
        }
    }
}

/// The scripts that are written without spaces between words.
#[derive(Clone, Copy, PartialEq)]
enum Script {
    Han,
    Hangul,
    Hiragana,
    Katakana,
    /// Rare Chinese letters.
    Rare,
    Thai,
    Lao,
    Myanmar,
    Khmer,
    Tibetan,
}

fn script(c: char, last: Option<Script>) -> Option<Script> {
    use Script::*;
    Some(match c as u32 {
        ..0xe00 => return None,
        0x4e00..=0x9fd5 => Han,
        0xac00..=0xd7a3 | 0x1100..=0x11ff | 0x3130..=0x318f | 0xa960..=0xa97f | 0xd7b0..=0xd7ff => Hangul,
        0x3041..=0x3096 | 0x309d..=0x309f => Hiragana,
        // The signs of a long vowel.
        0x30fc | 0xff70 => {
            if last == Some(Hiragana) {
                Hiragana
            } else {
                Katakana
            }
        }
        0x30a1..=0x30fa | 0x30fd..=0x30ff | 0x31f0..=0x31ff | 0xff66..=0xff6f | 0xff71..=0xff9f => Katakana,
        0x3400..=0x4dbf | 0x9fd6..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x323af => Rare,
        _ if !is_alnum(c) => return None,
        0xe00..=0xe7f => Thai,
        0xe80..=0xeff => Lao,
        0x1000..=0x109f | 0xa9e0..=0xa9ff | 0xaa60..=0xaa7f => Myanmar,
        0x1780..=0x17ff => Khmer,
        0xf00..=0xfff => Tibetan,
        _ => return None,
    })
}

fn is_mark(c: char) -> bool {
    category(c).starts_with('M')
}

/// Whether the index sees a character as part of a word.
fn is_word(c: char) -> bool {
    is_alnum(c) || category(c) == "Co"
}

fn first(cluster: &str) -> char {
    cluster.chars().next().unwrap_or_default()
}

/// Letters with their marks, as long as the script is the same.
type Run<'a> = (Option<Script>, Vec<&'a str>);

fn runs(text: &str) -> Vec<Run<'_>> {
    let mut out: Vec<Run> = Vec::new();
    let mut last = None;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let after = &rest[c.len_utf8()..];
        let end = rest.len() - after.trim_start_matches(is_mark).len();
        let own = script(c, last);
        match out.last_mut() {
            Some((script, clusters)) if *script == own => clusters.push(&rest[..end]),
            _ => out.push((own, vec![&rest[..end]])),
        }
        last = own;
        rest = &rest[end..];
    }
    out
}

fn han_words(clusters: &[&str], out: &mut Vec<String>) {
    let text: String = clusters.concat();
    let mut parts = Vec::new();
    // Marks are words of their own to jieba, but belong to the word before.
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let end = rest.find(is_mark).unwrap_or(rest.len());
        let letters: Vec<char> = rest[..end].chars().collect();
        if !letters.is_empty() {
            WORDS.cut(&letters, &mut parts);
        }
        let after = rest[end..].trim_start_matches(is_mark);
        let marks = &rest[end..rest.len() - after.len()];
        if let Some(last) = parts.last_mut() {
            last.push_str(marks);
        }
        rest = after;
    }
    out.append(&mut parts);
}

/// Text as it is put into the index.
pub fn for_index(text: &str) -> String {
    let text: String = text.nfc().collect();
    let mut out: Vec<String> = Vec::new();
    for (script, clusters) in runs(&text) {
        match script {
            Some(Script::Han) => han_words(&clusters, &mut out),
            Some(_) => out.extend(clusters.into_iter().map(str::to_string)),
            None => {
                let mut plain = String::new();
                for cluster in clusters {
                    let letter = first(cluster);
                    if cluster.len() > letter.len_utf8() && !is_word(letter) {
                        out.extend((!plain.is_empty()).then(|| std::mem::take(&mut plain)));
                        out.push(cluster.into());
                    } else {
                        plain.push_str(cluster);
                    }
                }
                out.extend((!plain.is_empty()).then_some(plain));
            }
        }
    }
    out.join("\x1f")
}

/// Whether a run touches the one next to it as words do.
fn has_word_at((script, clusters): &Run, is_start: bool) -> bool {
    let cluster = if is_start { clusters.first() } else { clusters.last() };
    script.is_some() || cluster.is_some_and(|cluster| is_alnum(first(cluster)))
}

/// What is looked for, with spaces between its words.
fn for_query(text: &str) -> String {
    let text = text.nfc().collect::<String>().replace(BREAK, " ");
    let runs = runs(&text);
    let mut out: Vec<String> = Vec::new();
    for (at, (script, clusters)) in runs.iter().enumerate() {
        let is_joined = || {
            at > 0 && has_word_at(&runs[at - 1], false) || runs.get(at + 1).is_some_and(|run| has_word_at(run, true))
        };
        match script {
            Some(Script::Han) => han_words(clusters, &mut out),
            None => {
                let mut word = String::new();
                for cluster in clusters {
                    if is_word(first(cluster)) {
                        word.push_str(cluster);
                        continue;
                    }
                    out.extend((!word.is_empty()).then(|| std::mem::take(&mut word)));
                    if *cluster == "*" {
                        out.push("*".into());
                    }
                }
                out.extend((!word.is_empty()).then_some(word));
            }
            Some(Script::Hiragana) if is_joined() => out.extend(clusters.iter().map(|cluster| cluster.to_string())),
            Some(_) => out.push(clusters.join("\x1f")),
        }
    }
    out.join(" ")
}

/// The words of a query in the language of the index. A star stands for any
/// end of a word.
pub fn query(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let text = for_query(text);
    for word in text.split(|c| pyext::is_space(c) && c != BREAK).filter(|word| !word.is_empty()) {
        let term = word.trim_end_matches('*');
        if term.is_empty() {
            if let Some(last) = out.last_mut().filter(|last| !last.ends_with('*')) {
                last.push('*');
            }
        } else if term.chars().any(is_word) {
            let star = if term == word { "" } else { "*" };
            out.push(format!("\"{}\"{star}", term.replace('"', "\"\"")));
        }
    }
    out
}

pub fn without_breaks(text: &str) -> String {
    text.replace(BREAK, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chinese_is_cut_into_words() {
        let words = |text| for_index(text).replace(BREAK, "|");
        assert_eq!(words("我来到北京清华大学"), "我|来到|北京|清华大学");
        assert_eq!(words("他来到了网易杭研大厦"), "他|来到|了|网易|杭研|大厦");
        assert_eq!(words("MinerU 解析PDF文档"), "MinerU |解析|PDF|文档");
        assert_eq!(words("カタカナ"), "カ|タ|カ|ナ");
    }

    #[test]
    fn stars_end_words() {
        assert_eq!(query("foo-bar* \"x\" *"), ["\"foo\"", "\"bar\"*", "\"x\"*"]);
        assert!(query("* -").is_empty());
    }
}
