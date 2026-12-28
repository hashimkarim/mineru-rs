//! Tables without lines: the port of `model/table/rec/lynxtsr`. One model
//! finds where rows and columns end, a second one which cells are merged.

mod cells;
mod decode;
mod reread;

use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use imgops::{Image, Rgb};
use vision::{Input, Result, Session, Tensor, text};

use crate::pixels::Gray;
use crate::text::{Part, order};
use crate::{BBox, Kind, Quad, Word, corners};
use decode::{BAND, CANVAS, Join, MAX_CELLS, POSITIONS};

pub struct Model {
    splitter: Session,
    head: Session,
}

/// The rows and columns of a table, and how its cells are merged.
struct Grid {
    joins: Image<Join>,
    rows: Vec<f64>,
    columns: Vec<f64>,
}

/// A piece of text in a cell.
#[derive(Clone)]
struct Span {
    bbox: BBox,
    word: Arc<Word>,
    /// Set if this is only a part of the word.
    text: Option<String>,
}

impl Span {
    fn text(&self) -> &str {
        self.text.as_deref().unwrap_or(&self.word.text)
    }

    fn part(&self) -> Part<'_> {
        Part { bbox: self.bbox, text: self.text(), kind: self.word.kind }
    }

    fn is_text(&self) -> bool {
        self.word.kind == Kind::Text
    }
}

#[derive(Clone)]
struct Cell {
    rows: Range<usize>,
    columns: Range<usize>,
    bbox: BBox,
    spans: Vec<Span>,
}

/// The cells of a table with their text.
pub struct Structure {
    rows: Vec<f64>,
    columns: Vec<f64>,
    cells: Vec<Cell>,
}

impl Structure {
    pub fn quads(&self) -> Vec<Quad> {
        self.cells.iter().map(|c| corners(c.bbox)).collect()
    }
}

impl Model {
    /// Reads the models from their folder.
    pub fn open(folder: &Path) -> Result<Self> {
        Ok(Self {
            splitter: Session::open(&folder.join("eyes_splitter.onnx"))?.on_any_card(),
            head: Session::open(&folder.join("head.onnx"))?,
        })
    }

    fn grid(&self, image: &Rgb) -> Result<Grid> {
        let canvas = decode::Canvas::new(image);
        let side = CANVAS as usize;
        let input = Tensor::new(&[1, side, side, 3], canvas.pixels());
        let mut out = self.splitter.run(&[("canvas", Input::U8(&input))])?;
        let (mut across, down, counts) = (out.f32(0), out.f32(1), out.f32(2));
        let (coarse, fine) = (out.f32(3), out.f32(4));
        across.data[canvas.rows.min(POSITIONS)..].fill(f32::NEG_INFINITY);
        let horizontal = decode::row_cuts(&across.data);
        let count = decode::greatest(&counts.data);
        let vertical = decode::column_cuts(&down.data, canvas.columns, count, &canvas.image);

        let (w, h) = (image.w as f64, image.h as f64);
        let scale = CANVAS / w.max(h);
        let edges = |cuts: &[usize], end: f64| -> Vec<f64> {
            let inner = cuts.iter().map(|q| (*q as f64 + 0.5) * BAND);
            std::iter::once(0.0).chain(inner).chain([end]).collect()
        };
        let (ys, xs) = (edges(&horizontal, h * scale), edges(&vertical, w * scale));
        let (rows, columns) = (ys.len() - 1, xs.len() - 1);
        let (joins, kept_rows, kept_columns) = if rows * columns > MAX_CELLS {
            (Image::new(columns, rows, Join::None), (0..rows).collect(), (0..columns).collect())
        } else {
            let place = |r: usize, c: usize| [xs[c], ys[r], xs[c + 1], ys[r + 1]].map(|v| v as f32);
            let boxes = (0..rows * columns).flat_map(|i| place(i / columns, i % columns)).collect();
            let boxes = Tensor::new(&[rows, columns, 4], boxes);
            let inputs = [("f0", Input::F32(&coarse)), ("f1", Input::F32(&fine)), ("boxes", Input::F32(&boxes))];
            let mut out = self.head.run(&inputs)?;
            decode::joins((columns, rows), &out.f32(0).data, &out.f32(1).data)
        };
        let places = |kept: Vec<usize>, edges: &[f64], end: f64| -> Vec<f64> {
            kept.into_iter().map(|q| edges[q] / scale).chain([end]).collect()
        };
        Ok(Grid { joins, rows: places(kept_rows, &ys, h), columns: places(kept_columns, &xs, w) })
    }

    pub fn detect(&self, image: &Rgb, words: &[Arc<Word>]) -> Result<Structure> {
        let Grid { joins, rows, columns } = self.grid(image)?;
        let cells = cells::build(&joins, &rows, &columns, words);
        Ok(Structure { rows, columns, cells })
    }

    pub fn render(&self, reader: &text::Model, image: &Rgb, gray: &Gray, table: &Structure) -> Result<String> {
        if table.cells.is_empty() {
            return Ok(String::new());
        }
        let mut cells = table.cells.clone();
        let texts = reread::refine(reader, image, gray, &mut cells, &table.rows, &table.columns)?;
        let mut order: Vec<usize> = (0..cells.len()).collect();
        order.sort_by_key(|i| (cells[*i].rows.start, cells[*i].columns.start));
        let mut out = "<table>".to_owned();
        let mut order = order.into_iter().peekable();
        for row in 0..table.rows.len() - 1 {
            out += "<tr>";
            while let Some(i) = order.next_if(|i| cells[*i].rows.start == row) {
                out += "<td";
                for (name, n) in [("rowspan", cells[i].rows.len()), ("colspan", cells[i].columns.len())] {
                    if n > 1 {
                        out += &format!(" {name}=\"{n}\"");
                    }
                }
                out += &format!(">{}</td>", texts[i]);
            }
            out += "</tr>";
        }
        Ok(out + "</table>")
    }
}

fn text_of(spans: &[Span]) -> String {
    order(&spans.iter().map(Span::part).collect::<Vec<_>>())
}
