//! The text of an RTF file as paragraphs, tables and formulas: the port of
//! the second part of `parser.py`.

use std::collections::{BTreeMap, HashMap};

use blocks::span::Styles;
use codec::CodePage;

use super::lexer::{Halves, Lexer, Skip, Token, byte, named_groups, skipped_after, special};
use super::math;
use super::prelude::{LAST_LEVEL, Level, Look, Prelude, Style};
use super::tables::{Builder, Table};
use crate::markers::Marker;
use crate::{Result, rich, wrong};

/// How deep tables may be inside each other.
const DEEPEST_TABLE: i64 = 4;
/// How large all pictures may be together.
const MOST_PICTURE_BYTES: usize = 128 << 20;

const BULLETS: [&str; 3] = ["•", "·", "\u{f0b7}"];

pub struct Picture {
    pub data: Vec<u8>,
    pub format: Format,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    #[default]
    Unknown,
    Png,
    Jpeg,
    Emf,
    Wmf,
    /// A bitmap of Windows without the header of its file.
    Bitmap,
}

pub enum Inline {
    Text {
        text: String,
        styles: Styles,
        link: Option<String>,
    },
    Equation(String),
    Picture(Picture),
    /// The number of a note in the document.
    Note(usize),
    Anchor(String),
    Break,
}

#[derive(Clone, Debug)]
pub struct ListItem {
    pub list: i64,
    pub level: i64,
    pub is_ordered: bool,
    pub start: i64,
    pub label: Option<String>,
}

pub struct Paragraph {
    pub inlines: Vec<Inline>,
    pub outline: Option<i64>,
    pub is_title: bool,
    pub look: Look,
    pub item: Option<ListItem>,
}

pub enum Block {
    Paragraph(Paragraph),
    Equation(String),
    Table(Table),
}

#[derive(Default)]
pub struct Document {
    pub blocks: Vec<Block>,
    pub notes: Vec<Vec<Block>>,
    pub headers: Vec<Block>,
    pub footers: Vec<Block>,
}

/// What the text of a group is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Place {
    #[default]
    Body,
    Nowhere,
    /// The group that offers a text twice, and the part in Unicode.
    Choice,
    Unicode,
    Object,
    Instruction,
    Picture,
    Math,
    ListText,
    Bookmark,
}

#[derive(Clone, Copy)]
struct State {
    styles: Styles,
    font: Option<i32>,
    /// How much text follows each number of a character.
    after_number: usize,
    is_hidden: bool,
    style: Option<i64>,
    outline: Option<i64>,
    list: Option<i64>,
    level: i64,
    is_in_table: bool,
    depth: i64,
    place: Place,
}

/// What a group is for.
enum Role {
    Field { start: usize, instruction: String },
    Note { is_comment: bool, outer: Output },
    Margin { is_header: bool, outer: Output },
    Picture(Capture),
    Math,
    ListText(String),
    Bookmark(String),
    Choice { parts: usize },
    Other,
}

struct Group {
    before: State,
    start: usize,
    /// It may be left out by who does not know it.
    is_optional: bool,
    role: Option<Role>,
}

#[derive(Default)]
struct Capture {
    format: Format,
    digits: Vec<u8>,
    binary: Option<Vec<u8>>,
}

impl Capture {
    fn control(&mut self, name: &str) {
        self.format = match name {
            "pngblip" => Format::Png,
            "jpegblip" => Format::Jpeg,
            "emfblip" => Format::Emf,
            "wmetafile" => Format::Wmf,
            "dibitmap" | "wbitmap" => Format::Bitmap,
            _ => return,
        };
    }

    fn byte(&mut self, value: Option<u8>) {
        match value {
            Some(value) => self.digits.extend(format!("{value:02x}").bytes()),
            None => self.digits.push(b'-'),
        }
    }

    /// The bytes of the picture. `None` if they are damaged.
    fn bytes(self) -> Option<Vec<u8>> {
        if let Some(data) = self.binary {
            return Some(data);
        }
        let is_space = |b: u8| matches!(b, b'\t'..=b'\r' | 0x1c..=b' ' | 0x85 | 0xa0);
        let mut digits = self.digits;
        digits.retain(|b| !is_space(*b));
        let (pairs, rest) = digits.as_chunks::<2>();
        let digit = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
        let read = |[a, b]: &[u8; 2]| Some(digit(*a)? << 4 | digit(*b)?);
        if rest.is_empty() { pairs.iter().map(read).collect() } else { None }
    }
}

/// The picture of a group, without the groups inside.
fn capture(group: &[u8]) -> Capture {
    let mut out = Capture::default();
    let mut depth = 0;
    for token in Lexer::new(group) {
        match token {
            Token::Open => depth += 1,
            Token::Close => depth = (depth - 1).max(0),
            _ if depth != 1 => {}
            Token::Word(name, _) => out.control(&name),
            Token::Binary(data) => out.binary = Some(data.to_vec()),
            Token::Hex(value) => out.byte(value),
            Token::Text(data) => out.digits.extend(data),
            Token::Symbol(_) => {}
        }
    }
    out
}

/// A text that is being written: the body, a note or a margin.
#[derive(Default)]
struct Output {
    blocks: Vec<Block>,
    inlines: Vec<Inline>,
    /// The text that looks the same up to here.
    text: String,
    styles: Styles,
    /// The mark that stands before a paragraph of a list.
    label: Option<String>,
    tables: BTreeMap<i64, Builder>,
}

impl Output {
    fn end_text(&mut self) {
        if !self.text.is_empty() {
            let text = std::mem::take(&mut self.text);
            self.inlines.push(Inline::Text { text, styles: self.styles, link: None });
        }
    }

    fn push(&mut self, inline: Inline) {
        self.end_text();
        self.inlines.push(inline);
    }

    fn table(&mut self, depth: i64) -> Result<&mut Builder> {
        if !(1..=DEEPEST_TABLE).contains(&depth) {
            return wrong("tables of an RTF file are too deep inside each other");
        }
        Ok(self.tables.entry(depth).or_default())
    }

    /// Puts a table that has ended where it belongs.
    fn place(&mut self, depth: i64, table: Option<Table>) -> Result<()> {
        match table {
            Some(table) if depth > 1 => self.table(depth - 1)?.add(Block::Table(table)),
            Some(table) => {
                self.blocks.push(Block::Table(table));
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn end_tables(&mut self) -> Result<()> {
        let depths: Vec<i64> = self.tables.keys().rev().copied().collect();
        for depth in depths {
            let table = self.tables.remove(&depth).unwrap_or_default().finish()?;
            self.place(depth, table)?;
        }
        // As in Python, what went into a table that was not there is lost.
        self.tables.clear();
        Ok(())
    }
}

struct Parser<'a> {
    data: &'a [u8],
    prelude: &'a Prelude,
    state: State,
    groups: Vec<Group>,
    output: Output,
    document: Document,
    /// Text whose characters are not known yet.
    bytes: Vec<u8>,
    skip: Skip,
    halves: Halves,
    counters: HashMap<(i64, i64), i64>,
    picture_bytes: usize,
}

/// Reads the text of a file, from the start of its first group.
pub fn parse(data: &[u8], prelude: &Prelude) -> Result<Document> {
    let state = State {
        styles: Styles::NONE,
        font: None,
        after_number: 1,
        is_hidden: false,
        style: None,
        outline: None,
        list: None,
        level: 0,
        is_in_table: false,
        depth: 0,
        place: Place::Body,
    };
    let mut parser = Parser {
        data,
        prelude,
        state,
        groups: Vec::new(),
        output: Output::default(),
        document: Document::default(),
        bytes: Vec::new(),
        skip: Skip(0),
        halves: Halves::default(),
        counters: HashMap::new(),
        picture_bytes: 0,
    };
    let mut lexer = Lexer::new(data);
    let mut start = 0;
    while let Some(token) = lexer.next() {
        parser.token(token, start, lexer.at)?;
        start = lexer.at;
    }
    parser.end_bytes();
    while !parser.groups.is_empty() {
        parser.close(data.len())?;
    }
    parser.end_output()?;
    parser.document.blocks = parser.output.blocks;
    Ok(parser.document)
}

impl Parser<'_> {
    fn token(&mut self, token: Token, start: usize, end: usize) -> Result<()> {
        match token {
            Token::Open => {
                self.end_bytes();
                self.open(start);
            }
            Token::Close => {
                self.end_bytes();
                self.close(end)?;
            }
            Token::Symbol(symbol) => {
                self.end_bytes();
                self.symbol(symbol)?;
            }
            Token::Word(name, number) => {
                self.end_bytes();
                self.word(&name, number)?;
            }
            Token::Hex(value) => match self.state.place {
                Place::Picture => {
                    if let Some(capture) = self.own_picture() {
                        capture.byte(value);
                    }
                }
                Place::Math | Place::Nowhere => {}
                _ => {
                    if !self.skip.one() {
                        self.bytes.push(byte(value)?);
                    }
                }
            },
            Token::Text(data) => match self.state.place {
                Place::Picture => {
                    if let Some(capture) = self.own_picture() {
                        capture.digits.extend(data);
                    }
                }
                Place::Math | Place::Nowhere => {}
                _ => self.bytes.extend(self.skip.text(data)),
            },
            Token::Binary(data) => {
                if self.state.place == Place::Picture
                    && let Some(capture) = self.own_picture()
                {
                    capture.binary = Some(data.to_vec());
                }
            }
        }
        Ok(())
    }

    /// The picture, if the current group is its own.
    fn own_picture(&mut self) -> Option<&mut Capture> {
        match self.groups.last_mut()?.role.as_mut()? {
            Role::Picture(capture) => Some(capture),
            _ => None,
        }
    }

    /// The innermost role that is of some kind.
    fn nearest<T>(&mut self, get: impl FnMut(&mut Role) -> Option<&mut T>) -> Option<&mut T> {
        self.groups.iter_mut().rev().filter_map(|group| group.role.as_mut()).find_map(get)
    }

    fn open(&mut self, start: usize) {
        let before = self.state;
        if let Some(Group { role: Some(Role::Choice { parts }), .. }) = self.groups.last_mut() {
            *parts += 1;
            self.state.place = if *parts == 2 { Place::Unicode } else { Place::Nowhere };
        }
        self.groups.push(Group { before, start, is_optional: false, role: None });
    }

    fn close(&mut self, end: usize) -> Result<()> {
        let Some(group) = self.groups.pop() else { return Ok(()) };
        let trimmed = |text: String| Some(pyext::strip(&text).to_string()).filter(|text| !text.is_empty());
        match group.role {
            Some(Role::Field { start, instruction }) => self.end_field(start, &instruction),
            Some(Role::Note { is_comment, outer }) => {
                self.end_output()?;
                let blocks = std::mem::replace(&mut self.output, outer).blocks;
                if !blocks.is_empty() {
                    self.document.notes.push(blocks);
                    if !is_comment {
                        self.output.push(Inline::Note(self.document.notes.len() - 1));
                    }
                }
            }
            Some(Role::Margin { is_header, outer }) => {
                self.end_output()?;
                let blocks = std::mem::replace(&mut self.output, outer).blocks;
                let margin = if is_header { &mut self.document.headers } else { &mut self.document.footers };
                margin.extend(blocks);
            }
            Some(Role::Picture(capture)) => {
                self.add_picture(capture)?;
            }
            Some(Role::Math) => self.end_math(&self.data[group.start..end])?,
            Some(Role::ListText(text)) => {
                if let Some(label) = trimmed(text.replace('\t', " ")) {
                    self.output.label = Some(label);
                }
            }
            Some(Role::Bookmark(name)) => {
                if let Some(name) = trimmed(name) {
                    self.output.push(Inline::Anchor(name));
                }
            }
            Some(Role::Choice { .. } | Role::Other) | None => {}
        }
        self.state = group.before;
        Ok(())
    }

    /// The role that a control word gives to the current group.
    fn role(&mut self, name: &str) -> Option<Role> {
        let is_optional = self.groups.last().filter(|group| group.role.is_none())?.is_optional;
        if name == "ud" && self.state.place == Place::Unicode {
            let is_choice = |group: &&Group| matches!(group.role, Some(Role::Choice { .. }));
            if let Some(choice) = self.groups.iter().rev().find(is_choice) {
                self.state.place = choice.before.place;
                return Some(Role::Other);
            }
        }
        if matches!(self.state.place, Place::Math | Place::Picture | Place::Nowhere) {
            return None;
        }
        let (place, role) = match name {
            "upr" => (Place::Choice, Role::Choice { parts: 0 }),
            "atnauthor" | "atnid" | "background" | "blipuid" | "colortbl" | "colorschememapping" | "datafield"
            | "datastore" | "defchp" | "defpap" | "doccomm" | "docvar" | "filetbl" | "fonttbl" | "generator"
            | "info" | "latentstyles" | "listoverridetable" | "listtable" | "nonshppict" | "objdata" | "operator"
            | "panose" | "revtbl" | "rsidtbl" | "stylesheet" | "themedata" | "userprops" | "wgrffmtfilter"
            | "xmlnstbl" | "bkmkend" => (Place::Nowhere, Role::Other),
            "field" => {
                self.output.end_text();
                let start = self.output.inlines.len();
                (self.state.place, Role::Field { start, instruction: String::new() })
            }
            "object" => (Place::Object, Role::Other),
            "result" if self.state.place == Place::Object => (Place::Body, Role::Other),
            "fldinst" => (Place::Instruction, Role::Other),
            "fldrslt" => (Place::Body, Role::Other),
            "footnote" | "endnote" | "annotation" => {
                let is_comment = name == "annotation";
                self.state.is_hidden &= !is_comment;
                (Place::Body, Role::Note { is_comment, outer: std::mem::take(&mut self.output) })
            }
            "header" | "headerf" | "headerl" | "headerr" | "footer" | "footerf" | "footerl" | "footerr" => {
                let is_header = name.starts_with("header");
                (Place::Body, Role::Margin { is_header, outer: std::mem::take(&mut self.output) })
            }
            "pict" => (Place::Picture, Role::Picture(Capture::default())),
            "mmath" => (Place::Math, Role::Math),
            "listtext" | "pntext" => (Place::ListText, Role::ListText(String::new())),
            "bkmkstart" => (Place::Bookmark, Role::Bookmark(String::new())),
            "shppict" | "nesttableprops" => (self.state.place, Role::Other),
            "pn" => {
                self.default_list(-1);
                (self.state.place, Role::Other)
            }
            _ if is_optional => (Place::Nowhere, Role::Other),
            _ => return None,
        };
        self.state.place = place;
        Some(role)
    }

    fn default_list(&mut self, list: i64) {
        self.state.list = Some(self.state.list.filter(|list| *list != 0).unwrap_or(list));
    }

    fn end_field(&mut self, start: usize, instruction: &str) {
        self.output.end_text();
        let found =
            pyext::re!(r#"(?i)\bHYPERLINK\b(\s+\\l)?\s+(?:"([^"]*)"|(\S+))"#).captures(pyext::strip(instruction));
        let Some(found) = found else { return };
        let part = |i: usize| found.get(i).map(|part| part.as_str()).filter(|part| !part.is_empty());
        let target = part(2).or(part(3)).unwrap_or_default();
        let target = match part(1) {
            Some(_) => format!("#{}", target.trim_start_matches('#')),
            None => target.to_string(),
        };
        let Some(target) = rich::link(&target) else { return };
        for inline in self.output.inlines.iter_mut().skip(start) {
            if let Inline::Text { link, .. } = inline {
                *link = Some(target.clone());
            }
        }
    }

    /// Adds a picture, unless it is damaged. Says whether it did.
    fn add_picture(&mut self, capture: Capture) -> Result<bool> {
        let format = capture.format;
        let Some(data) = capture.bytes().filter(|data| !data.is_empty()) else { return Ok(false) };
        self.picture_bytes += data.len();
        if self.picture_bytes > MOST_PICTURE_BYTES {
            return wrong("the pictures of an RTF file are too large");
        }
        self.output.push(Inline::Picture(Picture { data, format }));
        Ok(true)
    }

    fn end_math(&mut self, data: &[u8]) -> Result<()> {
        let (found, is_display) = math::formulas(data, self.page()).unwrap_or_default();
        if found.is_empty() {
            // There may be a picture of it.
            for group in named_groups(data, "pict")? {
                if self.add_picture(capture(group))? {
                    break;
                }
            }
        } else if is_display {
            self.end_paragraph()?;
            self.output.end_tables()?;
            self.output.blocks.extend(found.into_iter().map(Block::Equation));
        } else {
            found.into_iter().for_each(|latex| self.output.push(Inline::Equation(latex)));
        }
        Ok(())
    }

    fn symbol(&mut self, symbol: u8) -> Result<()> {
        if symbol == b'*'
            && let Some(group) = self.groups.last_mut()
        {
            group.is_optional = true;
            return Ok(());
        }
        if self.skip.one() {
            return Ok(());
        }
        match symbol {
            b'\n' => self.end_paragraph()?,
            b'\\' => self.text("\\"),
            b'{' => self.text("{"),
            b'}' => self.text("}"),
            b'~' => self.text("\u{a0}"),
            b'_' => self.text("-"),
            _ => {}
        }
        Ok(())
    }

    fn word(&mut self, name: &str, number: Option<i32>) -> Result<()> {
        if let Some(role) = self.role(name) {
            if let Some(group) = self.groups.last_mut() {
                group.role = Some(role);
            }
            return Ok(());
        }
        // This only tells the kind of a note, which nobody asks for.
        if name == "ftnalt" {
            return Ok(());
        }
        if self.state.place == Place::Picture {
            if let Some(capture) = self.nearest(|role| match role {
                Role::Picture(capture) => Some(capture),
                _ => None,
            }) {
                capture.control(name);
            }
            return Ok(());
        }
        if matches!(self.state.place, Place::Math | Place::Nowhere) {
            return Ok(());
        }
        let state = &mut self.state;
        let mut set = |style: Styles, is_on: bool| {
            state.styles = if is_on { state.styles.with(style) } else { state.styles.without(style) };
        };
        let is_on = number != Some(0);
        let scripts = Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT);
        match (name, number) {
            ("u", Some(value)) => {
                let text = self.halves.add(value);
                self.text(&text);
                self.skip.0 = self.state.after_number;
            }
            ("u", None) => {}
            ("uc", _) => state.after_number = skipped_after(number),
            ("f", _) => state.font = number,
            ("s", Some(style)) => {
                state.style = Some(style.into());
                if let Some(style) = self.prelude.styles.get(&style.into()) {
                    state.outline = style.outline.or(state.outline);
                    state.styles = style.styles;
                }
            }
            ("outlinelevel", Some(level)) => state.outline = Some(level.max(0).into()),
            ("b", _) => set(Styles::BOLD, is_on),
            ("i", _) => set(Styles::ITALIC, is_on),
            ("ul" | "uld" | "uldash" | "uldb" | "ulth" | "ulw", _) => set(Styles::UNDERLINE, is_on),
            ("ulnone", _) => set(Styles::UNDERLINE, false),
            ("strike" | "striked", _) => set(Styles::STRIKETHROUGH, is_on),
            ("super", _) => state.styles = state.styles.without(scripts).with(Styles::SUPERSCRIPT),
            ("sub", _) => state.styles = state.styles.without(scripts).with(Styles::SUBSCRIPT),
            ("nosupersub", _) => set(scripts, false),
            ("v", _) => state.is_hidden = is_on,
            ("plain", _) => (state.styles, state.is_hidden) = (Styles::NONE, false),
            ("pard", _) => {
                let depth = state.depth;
                if depth > 1 {
                    self.set_depth(depth - 1)?;
                }
                let State { styles, font, after_number, is_hidden, place, .. } = self.state;
                self.state = State {
                    styles,
                    font,
                    after_number,
                    is_hidden,
                    place,
                    style: None,
                    outline: None,
                    list: None,
                    level: 0,
                    is_in_table: false,
                    depth: 0,
                };
            }
            ("par" | "sect", _) => self.end_paragraph()?,
            ("page" | "column" | "lbr", _) => self.output.push(Inline::Break),
            _ => {
                if let Some(text) = special(name) {
                    self.text(text);
                } else if !self.table_word(name, number)? {
                    self.list_word(name, number);
                }
            }
        }
        Ok(())
    }

    fn table_word(&mut self, name: &str, number: Option<i32>) -> Result<bool> {
        if name == "itap" {
            self.set_depth(number.unwrap_or(0).max(0).into())?;
            return Ok(true);
        }
        let depth = self.state.depth.max(1);
        match name {
            "trowd" => {
                self.state.is_in_table = true;
                self.state.list = None;
                self.state.level = 0;
                self.output.label = None;
                self.state.depth = depth;
                self.output.table(depth)?.start_row()?;
            }
            "intbl" => {
                self.state.is_in_table = number != Some(0);
                if self.state.is_in_table {
                    self.state.depth = depth;
                }
            }
            "trhdr" => self.output.table(depth)?.set_header(),
            "clmgf" => self.output.table(depth)?.join_left(false),
            "clmrg" => self.output.table(depth)?.join_left(true),
            "clvmgf" => self.output.table(depth)?.join_above(false),
            "clvmrg" => self.output.table(depth)?.join_above(true),
            "cellx" => self.output.table(depth)?.define(number)?,
            "cell" | "nestcell" => {
                self.end_paragraph()?;
                self.output.table(depth)?.end_cell()?;
            }
            "row" | "nestrow" => {
                self.end_paragraph()?;
                self.output.table(depth)?.end_row()?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn list_word(&mut self, name: &str, number: Option<i32>) {
        match (name, number) {
            ("ls", Some(list)) => self.state.list = Some(list.into()),
            ("ilvl", Some(level)) => self.state.level = i64::from(level).clamp(0, LAST_LEVEL),
            ("pnlvlblt", _) => self.default_list(-1),
            ("pndec" | "pnucrm" | "pnlcrm" | "pnucltr" | "pnlcltr", _) => self.default_list(-2),
            _ => {}
        }
    }

    /// Ends the tables that are deeper than this.
    fn set_depth(&mut self, depth: i64) -> Result<()> {
        if depth > DEEPEST_TABLE {
            return wrong("tables of an RTF file are too deep inside each other");
        }
        let deeper: Vec<i64> = self.output.tables.keys().rev().copied().filter(|other| *other > depth).collect();
        for depth in deeper {
            let table = self.output.tables.remove(&depth).unwrap_or_default().finish()?;
            self.output.place(depth, table)?;
        }
        self.state.depth = depth;
        Ok(())
    }

    fn page(&self) -> CodePage {
        let font = self.state.font.and_then(|font| self.prelude.fonts.get(&font.into()));
        font.copied().unwrap_or(self.prelude.page)
    }

    fn end_bytes(&mut self) {
        if !self.bytes.is_empty() {
            let text = self.page().decode_lossy(&std::mem::take(&mut self.bytes));
            self.text(&text);
        }
    }

    fn text(&mut self, text: &str) {
        if text.is_empty() || self.state.is_hidden {
            return;
        }
        let target = match self.state.place {
            Place::Body => {
                if self.output.styles != self.state.styles {
                    self.output.end_text();
                    self.output.styles = self.state.styles;
                }
                Some(&mut self.output.text)
            }
            Place::Instruction => self.nearest(|role| match role {
                Role::Field { instruction, .. } => Some(instruction),
                _ => None,
            }),
            Place::Bookmark => self.nearest(|role| if let Role::Bookmark(name) = role { Some(name) } else { None }),
            Place::ListText => self.nearest(|role| if let Role::ListText(text) = role { Some(text) } else { None }),
            _ => None,
        };
        if let Some(target) = target {
            target.push_str(text);
        }
    }

    fn list_item(&mut self) -> Option<ListItem> {
        let label = self.output.label.take();
        if self.state.list.is_none() && label.is_none() {
            return None;
        }
        let list = self.state.list.unwrap_or(0);
        let place = self.state.level;
        let level = match self.prelude.lists.get(&list) {
            Some(levels) => levels[levels.len().min(place as usize + 1) - 1],
            None => {
                let has_bullet =
                    label.as_ref().is_some_and(|label| BULLETS.iter().any(|bullet| label.contains(bullet)));
                Level::new(if has_bullet { Marker::Bullet } else { Marker::Decimal })
            }
        };
        let number = self.counters.entry((list, place)).or_insert(level.start - 1);
        *number += 1;
        let is_bullet = label.as_ref().is_some_and(|label| label == "o" || BULLETS.contains(&label.as_str()));
        let is_ordered = level.marker.is_ordered();
        let shown = match level.marker {
            // The largest Roman number.
            Marker::Roman { .. } if *number > 3999 => number.to_string(),
            marker => marker.show(*number),
        };
        let label = label.or_else(|| is_ordered.then(|| format!("{shown}.")));
        Some(ListItem { list, level: place, is_ordered: is_ordered && !is_bullet, start: level.start, label })
    }

    fn end_paragraph(&mut self) -> Result<()> {
        self.end_bytes();
        let rest = self.halves.finish();
        self.text(rest);
        self.output.end_text();
        let inlines = std::mem::take(&mut self.output.inlines);
        // Its number counts even if it is empty.
        let item = self.list_item();
        let shows = |inline: &Inline| match inline {
            Inline::Text { text, .. } => !rich::is_blank(text),
            _ => true,
        };
        if !inlines.iter().any(shows) {
            return Ok(());
        }
        let style = self.state.style.filter(|style| *style != 0).unwrap_or(-1);
        let style: Style = self.prelude.styles.get(&style).copied().unwrap_or_default();
        let outline = self.state.outline.or(style.outline);
        let paragraph =
            Block::Paragraph(Paragraph { inlines, outline, is_title: style.is_title, look: style.look, item });
        if self.state.is_in_table {
            return self.output.table(self.state.depth.max(1))?.add(paragraph);
        }
        self.output.end_tables()?;
        self.output.blocks.push(paragraph);
        Ok(())
    }

    fn end_output(&mut self) -> Result<()> {
        self.end_paragraph()?;
        self.output.end_tables()
    }
}
