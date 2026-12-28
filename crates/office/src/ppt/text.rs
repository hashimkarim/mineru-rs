//! The text of a presentation as paragraphs.

use std::collections::HashMap;
use std::rc::Rc;

use blocks::span::Styles as Looks;

use super::Reader;
use super::kinds::*;
use super::styles::{Level, Styles, levels};
use crate::Result;
use crate::legacy::art::{self, Record};
use crate::legacy::{i16_at, u16_at, u32_at};

/// Text that looks the same.
#[derive(Clone, PartialEq)]
pub struct Run {
    pub text: String,
    pub styles: Looks,
    /// Looks that differ in this are kept apart, even if none shows.
    raised: Option<i16>,
    pub link: Option<Rc<str>>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
    Sign,
    /// Numbers, and the first of them.
    Number(Option<u16>),
}

#[derive(Clone)]
pub struct Paragraph {
    pub runs: Vec<Run>,
    pub depth: usize,
    pub mark: Option<Mark>,
    numbering: u16,
}

impl Paragraph {
    pub fn text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }
}

/// A text with its kind.
#[derive(Clone)]
pub struct Text {
    pub paragraphs: Vec<Paragraph>,
    pub kind: u32,
}

/// The levels of each kind of text in a master.
pub type Master = HashMap<u32, Vec<Level>>;
pub type Links = HashMap<u32, Rc<str>>;

/// Text up to the zeros at its end.
pub fn utf16(data: &[u8]) -> String {
    let text = codec::utf16_lossy(&data[..data.len() / 2 * 2]);
    text.trim_end_matches('\0').to_string()
}

fn atom(record: &Record) -> Option<String> {
    match record.kind {
        CHARS => Some(utf16(record.data)),
        BYTES => Some(codec::CodePage::WESTERN.decode_lossy(record.data).trim_end_matches('\0').to_string()),
        _ => None,
    }
}

/// A part of a text that leads somewhere.
type Link = (u64, u64, Rc<str>);

/// The paragraphs of a text.
fn paragraphs(text: &str, styles: &Styles, master: &[Level], links: &[Link]) -> Vec<Paragraph> {
    let level = |depth: usize| master.get(depth.min(master.len().wrapping_sub(1))).copied().unwrap_or_default();
    let (mut paragraph_looks, mut looks) = (styles.paragraphs.places(), styles.characters.places());
    let mut out = Vec::new();
    let mut runs: Vec<Run> = Vec::new();
    // What the first character says about the paragraph.
    let mut first = None;
    let mut finish = |runs: &mut Vec<Run>, first: Option<(super::styles::Paragraph, u16)>| {
        let runs = std::mem::take(runs);
        let (own, numbering) = first.unwrap_or_default();
        if runs.iter().any(|run| !crate::rich::is_blank(&run.text)) {
            let has_bullet = own.has_bullet.or(level(own.depth).has_bullet) == Some(true);
            out.push(Paragraph { runs, depth: own.depth, mark: has_bullet.then_some(Mark::Sign), numbering });
        }
    };
    let mut place = 0;
    for c in text.chars() {
        let own = paragraph_looks.at(place);
        let look = looks.at(place);
        first.get_or_insert((own, look.numbering));
        let start = place;
        place += c.len_utf16() as u64;
        let shown = match c {
            '\r' => {
                finish(&mut runs, first.take());
                continue;
            }
            '\x0b' | '\n' => '\n',
            '\t' => c,
            _ if pyext::category(c).starts_with('C') => continue,
            _ => c,
        };
        let base = level(own.depth).look;
        let link = links.iter().find(|(from, to, _)| (*from..*to).contains(&start)).map(|(.., link)| link.clone());
        let raised = look.raised.or(base.raised);
        let mut styles = Looks::NONE;
        for (style, is_on) in [
            (Looks::BOLD, look.bold.or(base.bold) == Some(true)),
            (Looks::ITALIC, look.italic.or(base.italic) == Some(true)),
            (Looks::UNDERLINE, look.underline.unwrap_or(base.underline == Some(true) || link.is_some())),
            (Looks::STRIKETHROUGH, look.strike == Some(true)),
            (Looks::SUPERSCRIPT, raised.is_some_and(|raised| raised > 0)),
            (Looks::SUBSCRIPT, raised.is_some_and(|raised| raised < 0)),
        ] {
            styles = if is_on { styles.with(style) } else { styles };
        }
        match runs.last_mut() {
            Some(last) if last.styles == styles && last.raised == raised && last.link == link => last.text.push(shown),
            _ => runs.push(Run { text: shown.into(), styles, raised, link }),
        }
    }
    finish(&mut runs, first);
    out
}

impl<'a> Reader<'a> {
    /// The addresses in a presentation by their numbers.
    pub fn links(&self, document: &Record<'a>) -> Result<Links> {
        let mut out = Links::new();
        for container in self.below(document)? {
            if container.kind != LINK || container.version != art::CONTAINER {
                continue;
            }
            let (mut number, mut address) = (None, None);
            for child in self.records(container.data)? {
                match child.kind {
                    LINK_ATOM => number = u32_at(child.data, 0),
                    STRING => address = Some(utf16(child.data)),
                    _ => {}
                }
            }
            let (Some(number), Some(address)) = (number, address) else { continue };
            match pyext::url::safe_link(&address, &["http", "https", "mailto"], pyext::url::Local::NONE) {
                Some(link) => drop(out.insert(number, link.into())),
                None => super::LOG.warning(&format!("a link to {address:?} is left out")),
            }
        }
        Ok(out)
    }

    /// The links in the records after a text.
    fn links_of(&self, records: &[Record<'a>], links: &Links) -> Result<Vec<Link>> {
        let mut out = Vec::new();
        let mut number = None;
        for record in records {
            for record in std::iter::once(*record).chain(self.below(record)?) {
                if record.kind == ACTION {
                    number = u32_at(record.data, 4);
                } else if record.kind == ACTION_PLACE
                    && let Some(link) = number.take().and_then(|number| links.get(&number))
                    && let (Some(from), Some(to)) = (u32_at(record.data, 0), u32_at(record.data, 4))
                    && from < to
                {
                    out.push((from.into(), to.into(), link.clone()));
                }
            }
        }
        Ok(out)
    }

    /// The texts in some records.
    pub fn texts(&self, records: &[Record<'a>], master: &Master, links: &Links) -> Result<Vec<Text>> {
        let mut out = Vec::new();
        let mut kind = 4;
        for (i, record) in records.iter().enumerate() {
            if record.kind == TEXT_HEADER {
                // Python takes 0, a title, for a number that is missing.
                kind = u32_at(record.data, 0).filter(|kind| *kind != 0).unwrap_or(4);
                continue;
            }
            let Some(text) = atom(record) else { continue };
            let rest = &records[i + 1..];
            let end = rest.iter().position(|next| matches!(next.kind, CHARS | BYTES | PERSIST)).unwrap_or(rest.len());
            let styles = rest[..end].iter().find(|record| record.kind == STYLES);
            let styles = styles.map(|record| Styles::read(record.data, text.encode_utf16().count() as u64));
            let levels = master.get(&kind).map_or(&[][..], |levels| levels);
            let links = self.links_of(&rest[..end], links)?;
            out.push(Text { paragraphs: paragraphs(&text, &styles.unwrap_or_default(), levels, &links), kind });
        }
        Ok(out)
    }

    /// The text of a shape. `outline` are those that the presentation has for
    /// the slide.
    pub fn text_of(
        &self,
        shape: &Record<'a>,
        outline: &[Text],
        master: &Master,
        links: &Links,
    ) -> Result<Option<Text>> {
        let Some(place) = self.children(shape)?.into_iter().find(|child| child.kind == TEXT_BOX) else {
            return Ok(None);
        };
        let records = self.below(&place)?;
        let mut found = self.texts(&records, master, links)?.into_iter().next();
        if found.is_none() {
            let number = records.iter().filter(|record| record.kind == OUTLINE).find_map(|r| u32_at(r.data, 0));
            let Some(number) = number.map(|number| number as usize) else { return Ok(None) };
            found = outline.get(number).or_else(|| outline.get(number.checked_sub(1)?)).cloned();
        }
        if let Some(text) = &mut found {
            let numberings = self.numberings(shape)?;
            for paragraph in &mut text.paragraphs {
                if let Some(Some(mark)) = numberings.get(usize::from(paragraph.numbering)) {
                    paragraph.mark = *mark;
                }
            }
        }
        Ok(found)
    }

    /// The numberings that PowerPoint 2000 keeps for a shape. `None` for those
    /// that change nothing.
    fn numberings(&self, shape: &Record<'a>) -> Result<Vec<Option<Option<Mark>>>> {
        for tag in self.below(shape)? {
            if tag.kind != TAG || tag.version != art::CONTAINER {
                continue;
            }
            let children = self.records(tag.data)?;
            let is_marked = children.iter().any(|child| child.kind == STRING && utf16(child.data) == "___PPT9");
            let Some(data) = children.iter().find(|child| child.kind == TAG_DATA).filter(|_| is_marked) else {
                continue;
            };
            if let Some(atom) = self.at(data.data, 0)?.filter(|atom| atom.kind == NUMBERINGS) {
                return Ok(numberings(atom.data));
            }
        }
        Ok(Vec::new())
    }

    /// How the text of a master looks.
    pub fn master(&self, record: &Record<'a>) -> Result<Master> {
        let mut out = Master::new();
        for child in self.below(record)? {
            if child.kind == MASTER_STYLES {
                out.entry(child.instance.into()).or_insert_with(|| levels(child.data, child.instance));
            }
        }
        Ok(out)
    }
}

fn numberings(data: &[u8]) -> Vec<Option<Option<Mark>>> {
    /// Reads one, and moves behind it.
    fn next(data: &[u8], at: &mut usize) -> Option<Option<Option<Mark>>> {
        let mask = u32_at(data, *at).filter(|mask| mask & !0x380_0000 == 0)?;
        let mut end = *at + 4;
        if mask & 0x80_0000 != 0 {
            end += 2;
        }
        let mut is_on = None;
        if mask & 0x200_0000 != 0 {
            is_on = Some(i16_at(data, end)? == 1);
            end += 2;
        }
        let mut start = None;
        if mask & 0x100_0000 != 0 {
            start = Some(u16_at(data, end + 2)?);
            end += 4;
        }
        // Changes to characters are not known.
        u32_at(data, end).filter(|mask| *mask == 0)?;
        let mask = u32_at(data, end + 4)?;
        end += 8;
        end += [(1, 2), (2, 2), (4, 2), (32, 4), (64, 2)]
            .iter()
            .map(|(bit, size)| (mask & bit) as usize / *bit as usize * size)
            .sum::<usize>();
        *at = Some(end).filter(|end| mask & 512 == 0 && *end <= data.len())?;
        Some(is_on.map(|is_on| is_on.then_some(Mark::Number(start))))
    }
    let mut at = 0;
    let mut out = Vec::new();
    while at + 12 <= data.len()
        && out.len() < 16
        && let Some(found) = next(data, &mut at)
    {
        out.push(found);
    }
    out
}
