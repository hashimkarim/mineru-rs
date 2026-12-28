//! Tables as rows of cells that may span several rows and columns: the port
//! of `content/table/{html,structure,rules,blocks}.py`.

pub mod edge;
pub mod merge;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use pyext::re;
use soup::{Id, Soup};

use crate::block::{BBox, Block, Content, Kind};
use crate::span::plain;
use crate::text::half_width;

/// Per column the cell that covers it: its row and its number there.
type Sources = HashMap<i64, (usize, usize)>;

pub use merge::{Columns, Merged, merge};

const CELLS: &[&str] = &["td", "th"];
/// Rows at the top that may be headers.
const HEADER_ROWS: usize = 5;

/// Which columns of the rows after the last are taken by cells above.
type Taken = BTreeMap<usize, BTreeSet<i64>>;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    index: usize,
    effective: i64,
    actual: i64,
}

#[derive(Clone, Debug, PartialEq)]
struct Signature {
    effective: i64,
    spans: Vec<(i64, i64)>,
    texts: Vec<String>,
}

/// The table of a block with what is known about its rows.
struct Table {
    soup: Soup,
    /// Where rows are added.
    body: Id,
    rows: Vec<Id>,
    columns: i64,
    front: Vec<Signature>,
    front_rows: Vec<Row>,
    last: Option<Row>,
    tail: Taken,
}

struct Scan {
    rows: Vec<Row>,
    columns: i64,
    last: Option<Row>,
    tail: Taken,
}

/// `None` where Python stops because it is no number.
fn span(soup: &Soup, cell: Id, name: &str) -> Option<i64> {
    match soup.attr(cell, name) {
        None => Some(1),
        Some(_) => pyext::parse_int(soup.attr_str(cell, name)?),
    }
}

fn spans(soup: &Soup, cell: Id) -> Option<(i64, i64)> {
    Some((span(soup, cell, "colspan")?, span(soup, cell, "rowspan")?))
}

fn scan(soup: &Soup, rows: &[Id]) -> Option<Scan> {
    let mut taken: Taken = BTreeMap::new();
    let mut out = Scan { rows: Vec::new(), columns: 0, last: None, tail: BTreeMap::new() };
    for (index, row) in rows.iter().enumerate() {
        let mut column = 0;
        let mut actual = 0;
        let cells = soup.find_all(*row, CELLS);
        for cell in &cells {
            while taken.get(&index).is_some_and(|t| t.contains(&column)) {
                column += 1;
            }
            let (width, height) = spans(soup, *cell)?;
            actual += width;
            for offset in 0..usize::try_from(height).unwrap_or(0) {
                taken.entry(index + offset).or_default().extend(column..column + width);
            }
            column += width;
            out.columns = out.columns.max(column);
        }
        let effective = taken.get(&index).and_then(|t| t.last()).map_or(0, |last| last + 1);
        out.columns = out.columns.max(effective);
        let row = Row { index, effective, actual };
        out.rows.push(row);
        if !cells.is_empty() {
            out.last = Some(row);
        }
    }
    let tail = taken.split_off(&rows.len());
    out.tail = tail.into_iter().filter(|(_, t)| !t.is_empty()).map(|(row, t)| (row - rows.len(), t)).collect();
    Some(out)
}

fn signature(soup: &Soup, row: Id, effective: i64) -> Option<Signature> {
    let cells = soup.find_all(row, CELLS);
    let text = |cell: &Id| pyext::split_ws(&half_width(&soup.text(*cell, "", false), true)).collect::<String>();
    Some(Signature {
        effective,
        spans: cells.iter().map(|cell| spans(soup, *cell)).collect::<Option<_>>()?,
        texts: cells.iter().map(text).collect(),
    })
}

impl Table {
    /// `None` without a table that has cells, or with spans that are no numbers.
    fn of(block: &Block) -> Option<Self> {
        let body = block.children().iter().find(|child| child.kind == Kind::TableBody)?;
        let Content::Plain(html) = &body.content else { return None };
        if html.is_empty() {
            return None;
        }
        let soup = Soup::parse(html);
        let body = soup.find(0, "tbody").or_else(|| soup.find(0, "table"))?;
        let rows = soup.find_all(0, &["tr"]);
        if rows.is_empty() {
            return None;
        }
        let mut table = Self {
            soup,
            body,
            rows,
            columns: 0,
            front: Vec::new(),
            front_rows: Vec::new(),
            last: None,
            tail: BTreeMap::new(),
        };
        table.measure()?;
        (table.columns > 0 && table.last.is_some()).then_some(table)
    }

    fn measure(&mut self) -> Option<()> {
        let all = scan(&self.soup, &self.rows)?;
        (self.columns, self.last, self.tail) = (all.columns, all.last, all.tail);
        let front = &self.rows[..self.rows.len().min(HEADER_ROWS + 1)];
        self.front_rows = scan(&self.soup, front)?.rows;
        let headers = front.iter().zip(&self.front_rows).take(HEADER_ROWS);
        self.front = headers.map(|(row, r)| signature(&self.soup, *row, r.effective)).collect::<Option<_>>()?;
        Some(())
    }

    /// For each column of a row the cell that covers it, as (row, cell of
    /// the row), and the number of columns up to there.
    fn sources(&self, target: usize) -> Option<(Sources, i64)> {
        let mut taken: HashMap<usize, Sources> = HashMap::new();
        let mut columns = 0;
        for index in 0..=target {
            let mut column = 0;
            for (number, cell) in self.soup.find_all(*self.rows.get(index)?, CELLS).into_iter().enumerate() {
                while taken.get(&index).is_some_and(|t| t.contains_key(&column)) {
                    column += 1;
                }
                let (width, height) = spans(&self.soup, cell)?;
                for offset in 0..usize::try_from(height).unwrap_or(0).min(target + 1 - index) {
                    taken
                        .entry(index + offset)
                        .or_default()
                        .extend((column..column + width).map(|c| (c, (index, number))));
                }
                column += width;
                columns = columns.max(column);
            }
        }
        Some((taken.remove(&target).unwrap_or_default(), columns))
    }

    /// The cells as they show in a row: from which column to which.
    fn segments(&self, target: usize) -> Option<Vec<(i64, i64)>> {
        let (sources, columns) = self.sources(target)?;
        let mut out: Vec<(i64, i64)> = Vec::new();
        let mut before = None;
        for column in 0..columns {
            let source = sources.get(&column);
            match out.last_mut() {
                Some(last) if source.is_some() && source == before => last.1 = column + 1,
                _ if source.is_some() => out.push((column, column + 1)),
                _ => {}
            }
            before = source;
        }
        Some(out)
    }

    /// How many rows at the top both tables share.
    fn shared_headers(&self, other: &Self) -> Option<usize> {
        let same = self.front.iter().zip(&other.front).take_while(|(a, b)| a == b).count();
        if same > 0 {
            return Some(same);
        }
        let mut count = 0;
        for (index, (a, b)) in self.front.iter().zip(&other.front).enumerate() {
            if a.texts != b.texts || self.segments(index)?.len() != other.segments(index)?.len() {
                break;
            }
            count += 1;
        }
        Some(count)
    }

    /// The headers with the rows that their cells reach into.
    fn whole_headers(&self, count: usize) -> Option<usize> {
        let mut count = count.min(self.rows.len());
        let mut index = 0;
        while index < count {
            for cell in self.soup.find_all(self.rows[index], CELLS) {
                let height = span(&self.soup, cell, "rowspan")?;
                if height > 1 {
                    count = count.max(index + height as usize).min(self.rows.len());
                }
            }
            index += 1;
        }
        Some(count)
    }

    /// Whether the last row of `previous` has the cells of the first one here.
    fn rows_match(&self, previous: &Self) -> Option<bool> {
        let last = previous.last?;
        let headers = self.whole_headers(previous.shared_headers(self)?)?;
        let Some(first) = self.front_rows.get(headers) else { return Some(false) };
        Some(
            last.effective == first.effective
                || last.actual == first.actual
                || previous.segments(last.index)?.len() == self.segments(first.index)?.len(),
        )
    }

    /// Whether the table goes on with the last one.
    fn follows(&self, block: &Block, previous: &Self, previous_block: &Block) -> Option<bool> {
        if !captions_allow(block, previous_block) || !have_same_width(block, previous_block) {
            return Some(false);
        }
        Some(self.columns == previous.columns || self.rows_match(previous)?)
    }
}

fn of_kind(block: &Block, kind: Kind) -> impl Iterator<Item = &Block> {
    block.children().iter().filter(move |child| child.kind == kind)
}

pub fn thousandths(bbox: Option<BBox>) -> Option<[i64; 4]> {
    let bbox = bbox.filter(|b| b.iter().all(|v| (0.0..=1.0).contains(v)))?;
    let bbox = bbox.map(|v| pyext::round0(v * 1000.0) as i64);
    (bbox[2] > bbox[0] && bbox[3] > bbox[1]).then_some(bbox)
}

fn captions_allow(block: &Block, previous: &Block) -> bool {
    let notes = of_kind(previous, Kind::TableFootnote).count();
    let body = of_kind(block, Kind::TableBody).next().and_then(|b| thousandths(b.bbox));
    let is_below = |caption: &&Block| {
        !is_continuation_caption(caption)
            && body.zip(thousandths(caption.bbox)).is_some_and(|(body, caption)| caption[1] >= body[3])
    };
    let mut captions = of_kind(block, Kind::TableCaption).filter(|c| !is_below(c)).peekable();
    if captions.peek().is_none() {
        return notes == 0;
    }
    captions.any(is_continuation_caption) && notes <= 1
}

fn have_same_width(block: &Block, previous: &Block) -> bool {
    let width = |block: &Block| {
        let bbox = thousandths(of_kind(block, Kind::TableBody).next().and_then(|b| b.bbox))?;
        Some(bbox[2] - bbox[0])
    };
    width(block).zip(width(previous)).is_some_and(|(a, b)| (a - b).abs() as f64 / (a.min(b) as f64) < 0.1)
}

fn is_continuation_caption(caption: &Block) -> bool {
    let text = plain(caption.spans());
    is_continuation(&text) || starts_as_continuation(&text)
}

fn starts_as_continuation(text: &str) -> bool {
    let text = half_width(pyext::strip(text), true).to_lowercase();
    ["续表", "续上表", "continued", "cont.", "cont’d"].iter().any(|marker| {
        let rest = text.strip_prefix(marker);
        rest.is_some_and(|rest| !marker.starts_with('c') || !rest.starts_with(pyext::is_alpha))
    })
}

/// Whether text says that a table goes on here.
pub fn is_continuation(text: &str) -> bool {
    let text = half_width(pyext::strip(text), true).to_lowercase();
    let ends = ["(续)", "(续表)", "(续上表)", "(continued)", "(cont.)", "(cont’d)", "(…continued)", "续表"];
    ends.iter().any(|end| text.ends_with(end))
        || text.strip_suffix("continued").is_some_and(|before| !before.ends_with(pyext::is_alpha))
        || text.contains("(continued)")
}

/// The box that overlaps are measured by.
fn body_box(block: &Block) -> Option<BBox> {
    let bbox = if block.children().is_empty() { block.bbox } else { block.body().and_then(|b| b.bbox) }?;
    (bbox.iter().all(|v| v.is_finite()) && bbox[2] > bbox[0] && bbox[3] > bbox[1]).then_some(bbox)
}

/// Whether a stamp lies on a table.
pub fn has_seal(table: &Block, seal: &Block) -> bool {
    body_box(table)
        .zip(body_box(seal))
        .is_some_and(|(a, b)| a[2].min(b[2]) > a[0].max(b[0]) && a[3].min(b[3]) > a[1].max(b[1]))
}

fn is_seal(block: &Block) -> bool {
    block.kind == Kind::Image && block.sub_type.as_deref() == Some("seal")
}

/// The table that a page begins or ends with.
fn at_edge<'a>(blocks: impl Iterator<Item = (usize, &'a Block)>) -> Option<usize> {
    let mut seals = Vec::new();
    for (index, block) in blocks.filter(|(_, b)| !b.kind.is_marginal()) {
        if is_seal(block) {
            seals.push(block);
        } else {
            let is_free = block.kind == Kind::Table && seals.iter().all(|seal| has_seal(block, seal));
            return is_free.then_some(index);
        }
    }
    None
}

/// Marks tables that go on from the page before. `pages` are the number of
/// each page and its blocks.
pub fn mark_continued(pages: &mut [(usize, Vec<Block>)]) {
    for block in pages.iter_mut().flat_map(|(_, blocks)| blocks).filter(|b| b.kind == Kind::Table) {
        block.continues = None;
    }
    let mut tables: HashMap<(usize, usize), Option<Table>> = HashMap::new();
    for page in (1..pages.len()).rev() {
        let (before, after) = (&pages[page - 1], &pages[page]);
        if after.0 != before.0 + 1 {
            continue;
        }
        let first = at_edge(after.1.iter().enumerate());
        let last = at_edge(before.1.iter().enumerate().rev());
        let (Some(first), Some(last)) = (first, last) else { continue };
        let (block, previous) = (&after.1[first], &before.1[last]);
        if block.hints.structure.is_some() || previous.hints.structure.is_some() {
            continue;
        }
        tables.entry((page, first)).or_insert_with(|| Table::of(block));
        tables.entry((page - 1, last)).or_insert_with(|| Table::of(previous));
        let (Some(table), Some(above)) = (&tables[&(page, first)], &tables[&(page - 1, last)]) else { continue };
        if table.follows(block, above, previous) == Some(true) {
            pages[page].1[first].continues = Some(true);
        }
    }
}

/// What makes a line the title of a table in English: `Table 1`, `Tab. IV`.
pub fn english_title_prefix(text: &str) -> Option<&str> {
    let re = re!(concat!(
        r"^(?i:table|tab\.?)(?:\s*(?P<colon>[:：])|\s+(?:\d+[A-Z]?(?:[.\-]\d+[A-Z]?)*",
        r"|[IVXLCDM]+(?:[.\-]\d+[A-Z]?)*|[A-Z](?:[.\-]?\d+[A-Z]?(?:[.\-]\d+[A-Z]?)*)?)(?=$|[\s:：.\-—]))"
    ));
    re.find(text).map(|found| &text[found])
}

/// Whether a line of text looks like the title of a table.
pub fn has_title_prefix(text: &str) -> bool {
    let text = pyext::strip(text);
    re!(r"^表(?:\s*[\d一二三四五六七八九十百千IVXLCDM]+|\s+\S|[:：])").is_match(text)
        || english_title_prefix(text).is_some()
}
