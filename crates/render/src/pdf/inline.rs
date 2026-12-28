//! The pieces of a line of text: the port of `pdf/inline.py`.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::rc::Rc;

use blocks::block::Kind;
use blocks::span::{Span, Styles};
use pyext::re;
use sha1::{Digest, Sha1};
use typeset::{Font, Formula, Fragment, Link, Look, Mark, Paragraph, Picture, Style};

use super::style::{ACCENT, MUTED};

/// The names of places in the file by the names in the document.
pub struct Anchors {
    names: HashMap<String, String>,
    attached: HashSet<String>,
}

impl Anchors {
    pub fn new(anchors: &[&str]) -> Anchors {
        const LONGEST: usize = 80;
        let mut names: HashMap<String, String> = HashMap::new();
        let mut used = HashSet::new();
        for anchor in anchors.iter().map(|anchor| pyext::strip(anchor)).filter(|anchor| !anchor.is_empty()) {
            if names.contains_key(anchor) {
                continue;
            }
            // The names are ASCII.
            let start = |name: &str, length: usize| name[..name.len().min(length)].to_string();
            let mut base = re!(r"[^A-Za-z0-9_]+").sub("_", anchor).trim_matches('_').to_string();
            if !base.starts_with(|c: char| c.is_ascii_alphabetic()) {
                base.insert_str(0, "b_");
            }
            let mut name = start(&base, LONGEST);
            if used.contains(&name) {
                let digest = Sha1::digest(anchor)[..5].iter().fold(String::new(), |mut text, byte| {
                    let _ = write!(text, "{byte:02x}");
                    text
                });
                name = format!("{}_{digest}", start(&base, LONGEST - digest.len() - 1));
                for number in 1.. {
                    if !used.contains(&name) {
                        break;
                    }
                    let end = format!("_{number}");
                    name = start(&name, LONGEST - end.len()) + &end;
                }
            }
            used.insert(name.clone());
            names.insert(anchor.into(), name);
        }
        Anchors { names, attached: HashSet::new() }
    }

    fn get(&self, anchor: &str) -> Option<&str> {
        self.names.get(pyext::strip(anchor)).map(String::as_str)
    }

    /// The name of a place the first time that it is there.
    fn attach(&mut self, anchor: &str) -> Option<String> {
        let anchor = pyext::strip(anchor);
        let name = self.names.get(anchor)?;
        self.attached.insert(anchor.into()).then(|| name.clone())
    }
}

/// Draws formulas, and each only once.
pub struct Formulas {
    font: OnceCell<mathdraw::Font>,
    known: HashMap<(String, bool, u64), Option<Rc<Formula>>>,
}

impl Formulas {
    pub fn new() -> Formulas {
        Formulas { font: OnceCell::new(), known: HashMap::new() }
    }

    /// Nothing if it cannot be drawn.
    pub fn draw(&mut self, latex: &str, is_block: bool, size: f64) -> Option<Rc<Formula>> {
        const MOST: usize = 512;
        let key = (latex.to_string(), is_block, size.to_bits());
        if let Some(known) = self.known.get(&key) {
            return known.clone();
        }
        let formula =
            Formula::new(self.font.get_or_init(mathdraw::Font::new), latex, is_block, size, "#1f2937").map(Rc::new);
        if formula.is_some() && self.known.len() < MOST {
            self.known.insert(key, formula.clone());
        }
        formula
    }
}

/// Makes paragraphs.
pub struct Inline {
    pub formulas: Formulas,
    pub anchors: Anchors,
    /// Whether there was a formula in a line before.
    has_formulas: bool,
}

/// What a paragraph is made of.
pub struct Text<'a> {
    pub spans: &'a [Span],
    pub style: &'a Rc<Style>,
    pub kind: Kind,
    pub anchor: Option<&'a str>,
    /// Whether the ends of lines in the text stay.
    pub keeps_lines: bool,
    /// How wide formulas may be.
    pub width: f64,
}

/// The look of text while the pieces are read.
#[derive(Clone)]
struct State {
    look: Look,
    font: Font,
    is_bold: bool,
    is_italic: bool,
}

struct Reader<'a> {
    inline: &'a mut Inline,
    size: f64,
    width: f64,
    keeps_lines: bool,
    fragments: Vec<Fragment>,
    /// Whether text goes on in the last piece, as no tag of ReportLab's markup
    /// would be between.
    goes_on: bool,
    marks: usize,
    links: usize,
}

impl State {
    fn new(style: &Style) -> State {
        let (is_bold, is_italic) = style.font.style();
        State { look: Look::new(style.font, style.size, style.color), font: style.font, is_bold, is_italic }
    }

    fn with_font(&self, font: Font) -> State {
        let (is_bold, is_italic) = font.style();
        State { look: self.look.clone(), font, is_bold, is_italic }
    }

    fn look(&self) -> Rc<Look> {
        Rc::new(Look { font: self.font.with(self.is_bold, self.is_italic), ..self.look.clone() })
    }
}

impl Inline {
    pub fn new(anchors: &[&str]) -> Inline {
        Inline { formulas: Formulas::new(), anchors: Anchors::new(anchors), has_formulas: false }
    }

    pub fn paragraph(&mut self, text: Text) -> Paragraph {
        let style = &**text.style;
        let state = State::new(style);
        let anchor = text.anchor.and_then(|anchor| self.anchors.attach(anchor));
        let mut reader = Reader::new(self, style.size, text.width, text.keeps_lines);
        if let Some(name) = anchor {
            reader.fragments.push(Fragment::anchor(state.look(), name));
        }
        reader.spans(text.spans, &state);
        let mut fragments = reader.fragments;
        if fragments.is_empty() {
            fragments.push(Fragment::text(state.look(), "\u{200b}"));
        }
        let mut style = text.style.clone();
        let is_code = matches!(text.kind, Kind::CodeBody | Kind::AlgorithmBody);
        let is_cjk = |fragment: &Fragment| {
            !fragment.text.is_empty() && [Font::CHINESE, Font::JAPANESE, Font::KOREAN].contains(&fragment.look.font)
        };
        if !is_code && fragments.iter().any(is_cjk) {
            let has_formulas = self.has_formulas && fragments.iter().any(Fragment::is_picture);
            let has_high_lines = style.has_high_lines || has_formulas;
            style = Rc::new(Style { is_cjk: true, has_high_lines, ..(*style).clone() });
        }
        Paragraph::new(style, fragments)
    }
}

impl<'a> Reader<'a> {
    fn new(inline: &'a mut Inline, size: f64, width: f64, keeps_lines: bool) -> Self {
        Reader { inline, size, width, keeps_lines, fragments: Vec::new(), goes_on: false, marks: 0, links: 0 }
    }

    fn spans(&mut self, spans: &[Span], state: &State) {
        for span in spans {
            match span {
                Span::Text { content, styles } => self.styled(content, *styles, state),
                Span::Code { content } => {
                    let mut state = state.with_font(Font::COURIER);
                    state.look.size = pyext::round_n((self.size * 0.9).max(6.0), 3);
                    self.goes_on = false;
                    self.text(&pyext::expand_tabs(content, 4), &state);
                    self.goes_on = false;
                }
                Span::Equation { content } => self.formula(content, state),
                Span::Link { url, content } => {
                    let to = match url.strip_prefix('#') {
                        Some(place) => self.inline.anchors.get(place).map(|name| format!("#{name}")),
                        None => (!url.is_empty()).then(|| pyext::strip(url).to_string()),
                    };
                    let Some(to) = to else {
                        self.spans(content, state);
                        continue;
                    };
                    let mut state = state.clone();
                    state.look.color = ACCENT;
                    state.look.links.push(Link { number: self.links, to });
                    self.links += 1;
                    self.mark(&mut state, false);
                    self.goes_on = false;
                    self.spans(content, &state);
                    self.goes_on = false;
                }
            }
        }
    }

    fn mark(&mut self, state: &mut State, is_strike: bool) {
        state.look.marks.push(Mark { number: self.marks, is_strike, rise: state.look.rise });
        self.marks += 1;
    }

    fn styled(&mut self, content: &str, styles: Styles, state: &State) {
        if content.is_empty() {
            return;
        }
        let mut state = state.clone();
        let is_above = styles.has(Styles::SUPERSCRIPT);
        if is_above || styles.has(Styles::SUBSCRIPT) {
            let look = &mut state.look;
            look.rise += if is_above { look.size * 0.5 } else { -(look.size * 0.5) };
            look.size -= f64::min(2.0, 0.2 * look.size);
        }
        if styles.has(Styles::STRIKETHROUGH) {
            self.mark(&mut state, true);
        }
        if styles.has(Styles::UNDERLINE) || styles.has(Styles::EMPHASIS) {
            self.mark(&mut state, false);
        }
        state.is_italic |= styles.has(Styles::ITALIC);
        state.is_bold |= styles.has(Styles::BOLD);
        self.goes_on &= styles == Styles::default();
        self.text(content, &state);
        self.goes_on &= styles == Styles::default();
    }

    fn formula(&mut self, latex: &str, state: &State) {
        let Some(mut formula) = self.inline.formulas.draw(latex, false, self.size) else {
            let mut state = state.with_font(Font::COURIER);
            state.look.color = MUTED;
            self.goes_on = false;
            self.text(&format!("${}$", pyext::expand_tabs(latex, 4)), &state);
            self.goes_on = false;
            return;
        };
        if self.width > 0.0 && formula.width > self.width {
            formula = Rc::new(formula.scaled(self.width / formula.width));
        }
        self.inline.has_formulas = true;
        self.fragments.push(Fragment::picture(state.look(), Picture::new(formula)));
        self.goes_on = false;
    }

    /// Adds text in the fonts that its characters need.
    fn text(&mut self, content: &str, state: &State) {
        let clean = |c| if is_wrong(c) { '\u{fffd}' } else { c };
        let mut run = String::new();
        let mut last = None;
        for c in content.chars().map(clean) {
            let font = font_for(c);
            if font != last {
                self.run(&std::mem::take(&mut run), last, state);
                last = font;
            }
            run.push(c);
        }
        self.run(&run, last, state);
    }

    /// Adds text in one font. ReportLab's reader makes signs that HTML needs
    /// pieces of their own.
    fn run(&mut self, text: &str, font: Option<Font>, state: &State) {
        if text.is_empty() {
            return;
        }
        let look = font.map_or_else(|| state.look(), |font| state.with_font(font).look());
        let text = if self.keeps_lines { text.into() } else { text.replace('\n', " ") };
        let pieces = split_signs(&text, &look);
        let mut pieces = pieces.into_iter().peekable();
        if self.goes_on
            && font.is_none()
            && let Some(last) = self.fragments.last_mut()
            && let Some(first) = pieces.next_if(|_| !text.starts_with(SIGNS))
        {
            last.text += &first.text;
        }
        self.fragments.extend(pieces);
        self.goes_on = font.is_none() && !text.ends_with(SIGNS);
    }
}

const SIGNS: [char; 4] = ['&', '<', '>', '\n'];

/// Text in pieces: signs that HTML needs and ends of lines are pieces of their
/// own, as ReportLab reads them.
pub fn split_signs(text: &str, look: &Rc<Look>) -> Vec<Fragment> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(SIGNS) {
        let (before, after) = rest.split_at(at);
        let (sign, after) = after.split_at(1);
        pieces.extend((!before.is_empty()).then(|| Fragment::text(look.clone(), before)));
        let is_end = sign == "\n";
        pieces.push(if is_end { Fragment::line_end(look.clone()) } else { Fragment::text(look.clone(), sign) });
        rest = after;
    }
    pieces.extend((!rest.is_empty()).then(|| Fragment::text(look.clone(), rest)));
    pieces
}

/// Text without styles, in the fonts that it needs.
pub fn pieces(text: &str, style: &Style) -> Vec<Fragment> {
    let mut inline = Inline::new(&[]);
    let state = State::new(style);
    let mut reader = Reader::new(&mut inline, style.size, f64::INFINITY, false);
    reader.text(text, &state);
    reader.fragments
}

fn is_wrong(c: char) -> bool {
    matches!(c, '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}')
}

/// Text as it can be in a PDF file.
pub fn clean(text: &str) -> String {
    text.replace(is_wrong, "\u{fffd}")
}

/// The font for a character that is not in the usual ones.
fn font_for(c: char) -> Option<Font> {
    match c {
        '•' => Some(Font::Unicode),
        '\u{3040}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9d}' => Some(Font::JAPANESE),
        '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' | '\u{ac00}'..='\u{d7af}' => Some(Font::KOREAN),
        '\u{2e80}'..='\u{303f}'
        | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}'
        | '\u{ff00}'..='\u{ff65}'
        | '\u{20000}'..='\u{2fa1f}' => Some(Font::CHINESE),
        _ if is_western(c) => None,
        _ => Some(Font::Unicode),
    }
}

/// Whether Windows code page 1252 has it.
fn is_western(c: char) -> bool {
    matches!(c, '\0'..='\x7f' | '\u{a0}'..='\u{ff}') || "€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ".contains(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(spans: &[Span]) -> Vec<String> {
        let mut inline = Inline::new(&["here"]);
        let style = crate::pdf::style::Styles::new().body;
        let state = State::new(&style);
        let mut reader = Reader::new(&mut inline, 10.0, 100.0, false);
        reader.spans(spans, &state);
        reader.fragments.into_iter().map(|fragment| fragment.text).collect()
    }

    #[test]
    fn plain_text_goes_on_in_one_piece() {
        assert_eq!(texts(&[Span::text("- "), Span::text("a\nb")]), ["- a b"]);
        assert_eq!(texts(&[Span::text("a&"), Span::text("b"), Span::text("c")]), ["a", "&", "bc"]);
        assert_eq!(texts(&[Span::text("a"), Span::text("模型"), Span::text("b")]), ["a", "模型", "b"]);
    }

    #[test]
    fn only_links_that_lead_somewhere_divide_text() {
        let link = |url: &str| Span::Link { url: url.into(), content: vec![Span::text("b")] };
        assert_eq!(texts(&[Span::text("a"), link("#gone"), Span::text("c")]), ["abc"]);
        assert_eq!(texts(&[Span::text("a"), link("#here"), Span::text("c")]), ["a", "b", "c"]);
    }
}
