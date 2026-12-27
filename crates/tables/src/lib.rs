//! Reads tables from pictures: the port of `model/table` of MinerU, as it
//! runs on processors.

mod gaps;
mod lynx;
mod marks;
mod pixels;
mod selection;
mod text;
mod wired;

pub use selection::{Models, read, read_alone};
pub use text::join_lines;

/// Left, top, right, bottom.
pub type BBox = [f64; 4];
/// The corners of a cell or a line from the top left one, clockwise.
pub type Quad = [[f64; 2]; 4];

/// A line of text in the table, or a picture or formula.
#[derive(Clone, Debug)]
pub struct Word {
    pub quad: Quad,
    /// HTML.
    pub text: String,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Text,
    Formula,
    /// A picture; its place is only a small box in its middle, so that it
    /// falls into one cell. This is where it really is.
    Picture(BBox),
}

impl Word {
    fn bbox(&self) -> BBox {
        bounds(&self.quad)
    }

    fn picture(&self) -> Option<BBox> {
        match self.kind {
            Kind::Picture(bbox) => Some(bbox),
            _ => None,
        }
    }
}

fn bounds(quad: &Quad) -> BBox {
    let least = |axis: usize| quad.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
    let most = |axis: usize| quad.iter().map(|p| p[axis]).fold(f64::NEG_INFINITY, f64::max);
    [least(0), least(1), most(0), most(1)]
}

fn corners([x0, y0, x1, y1]: BBox) -> Quad {
    [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}
