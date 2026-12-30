//! PP-DocLayoutV4: what is where on a page, in reading order. The port of
//! `model/layout/pp_doclayout_v4_{base,onnx}.py`.

mod clean;
mod decode;
pub mod paddle;
mod quads;

use std::path::Path;

use imgops::{Rgb, resize_cubic, resize_lanczos};

use crate::{Input, Result, Session, Tensor};
use decode::{Candidate, Found, Order};

macro_rules! labels {
    ($($label:ident $name:literal $threshold:literal,)*) => {
        /// The kinds of regions, in the order of the model.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Label { $($label,)* }

        impl Label {
            const ALL: &[Label] = &[$(Self::$label,)*];
            /// The least score that a region of each kind needs.
            const THRESHOLDS: &[f32] = &[$($threshold,)*];

            pub fn name(self) -> &'static str {
                match self { $(Self::$label => $name,)* }
            }
        }
    };
}

labels! {
    Abstract "abstract" 0.5,
    Algorithm "algorithm" 0.45,
    AsideText "aside_text" 0.45,
    Chart "chart" 0.45,
    Content "content" 0.45,
    DisplayFormula "display_formula" 0.4,
    DocTitle "doc_title" 0.4,
    FigureTitle "figure_title" 0.45,
    Footer "footer" 0.45,
    FooterImage "footer_image" 0.45,
    Footnote "footnote" 0.45,
    FormulaNumber "formula_number" 0.45,
    Header "header" 0.45,
    HeaderImage "header_image" 0.45,
    Image "image" 0.45,
    InlineFormula "inline_formula" 0.5,
    Number "number" 0.45,
    ParagraphTitle "paragraph_title" 0.4,
    Reference "reference" 0.45,
    ReferenceContent "reference_content" 0.45,
    Seal "seal" 0.45,
    Table "table" 0.45,
    Text "text" 0.4,
    VerticalText "vertical_text" 0.4,
    VisionFootnote "vision_footnote" 0.45,
}

impl Label {
    fn is_formula(self) -> bool {
        matches!(self, Self::DisplayFormula | Self::InlineFormula)
    }

    /// Pictures and tables, which have captions.
    fn is_visual(self) -> bool {
        matches!(self, Self::Image | Self::Chart | Self::Table | Self::Seal)
    }

    fn is_body_text(self) -> bool {
        matches!(self, Self::Text | Self::DocTitle | Self::ParagraphTitle)
    }
}

/// The corners of a region, from the top left one clockwise.
pub type Quad = [[f64; 2]; 4];

/// Whole pixels: left, top, right, bottom.
pub type Pixels = [i64; 4];

#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub label: Label,
    pub score: f64,
    pub bbox: Pixels,
    /// From 1, in reading order.
    pub index: usize,
}

const SIDE: usize = 800;

pub struct Model {
    session: Session,
}

impl Model {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self { session: Session::open(path)?.on_any_card() })
    }

    /// The regions of each page.
    pub fn read(&self, pages: &[&Rgb]) -> Result<Vec<Vec<Region>>> {
        let shapes = self.read_shapes(pages)?;
        Ok(shapes.into_iter().zip(pages).map(|(shape, page)| shape.regions(page.w, page.h)).collect())
    }

    /// The same with the corners of the regions and how the page is bent. The
    /// last digits depend on how many pages are read at once.
    pub fn read_shapes(&self, pages: &[&Rgb]) -> Result<Vec<Shape>> {
        let answers = self.run(pages, |page| resize_lanczos(page, SIDE, SIDE))?;
        let shape = |(answer, bend): (Answer, Option<[f64; 5]>)| {
            let Answer { candidates, relative, successor, n } = answer;
            let found = decode::decode(&candidates, &Order { relative: &relative, successor: &successor, n });
            Shape { found, candidates, relative, successor, n, bend }
        };
        Ok(answers.into_iter().map(shape).collect())
    }

    /// What the model says about a page that is made smaller in the way of
    /// PaddleOCR.
    pub fn read_for_paddle(&self, page: &Rgb) -> Result<Answer> {
        Ok(self.run(&[page], small_for_paddle)?.remove(0).0)
    }

    /// What the model says about each page, and how the pages are bent.
    fn run(&self, pages: &[&Rgb], shrink: impl Fn(&Rgb) -> Rgb) -> Result<Vec<(Answer, Option<[f64; 5]>)>> {
        let n = pages.len();
        if n == 0 {
            return Ok(Vec::new());
        }
        let mut image = Tensor::zeros(&[n, 3, SIDE, SIDE]);
        for (page, slot) in pages.iter().zip(image.data.as_chunks_mut::<{ 3 * SIDE * SIDE }>().0) {
            let small = shrink(page);
            for (channel, plane) in slot.as_chunks_mut::<{ SIDE * SIDE }>().0.iter_mut().enumerate() {
                for (out, pixel) in plane.iter_mut().zip(&small.data) {
                    *out = f32::from(pixel[channel]) * (1.0 / 255.0) as f32;
                }
            }
        }
        let side = SIDE as f32;
        let scales = pages.iter().flat_map(|p| [side / p.h as f32, side / p.w as f32]).collect();
        let mut out = self.session.run(&[
            ("image", Input::F32(&image)),
            ("scale_factor", Input::F32(&Tensor::new(&[n, 2], scales))),
            ("im_shape", Input::F32(&Tensor::new(&[n, 2], vec![side; 2 * n]))),
        ])?;
        if out.count() != 6 {
            return Err("the layout model does not give six outputs".into());
        }
        let (boxes, counts, queries) = (out.f32(0), out.i64(1), out.i64(2));
        let (relative, successor, bends) = (out.f32(3), out.f32(4), out.f32(5));
        let mut at = 0;
        (0..n)
            .map(|page| {
                let count = counts.data[page] as usize;
                let rows = &boxes.data[at * 10..(at + count) * 10];
                at += count;
                let n = relative.shape[1];
                let bend = <[f32; 5]>::try_from(bends.at(page)).ok().map(|b| b.map(f64::from));
                let (relative, successor) = (relative.at(page).to_vec(), successor.at(page).to_vec());
                let bend = bend.filter(|b| b.iter().all(|v| v.is_finite()));
                Ok((Answer::new(rows, &queries.at(page)[..count], relative, successor, n)?, bend))
            })
            .collect()
    }
}

/// A page as the model sees it in PaddleOCR.
fn small_for_paddle(page: &Rgb) -> Rgb {
    resize_cubic(page, SIDE, SIDE)
}

/// What the model says about one page.
pub struct Answer {
    candidates: Vec<Candidate>,
    relative: Vec<f32>,
    successor: Vec<f32>,
    /// How many queries there are.
    n: usize,
}

impl Answer {
    /// `rows` has ten numbers for each region: kind, score and four corners.
    /// `relative` and `successor` have `n` by `n`.
    pub fn new(rows: &[f32], queries: &[i64], relative: Vec<f32>, successor: Vec<f32>, n: usize) -> Result<Self> {
        Ok(Self { candidates: decode::candidates(rows, queries, n)?, relative, successor, n })
    }
}

/// The regions of one page, and what they were found from.
pub struct Shape {
    found: Vec<Found>,
    candidates: Vec<Candidate>,
    relative: Vec<f32>,
    successor: Vec<f32>,
    n: usize,
    /// How the page is turned and bent: the turn in degrees, how certain this
    /// is, the shear in degrees, and the tilt across and down.
    pub bend: Option<[f64; 5]>,
}

impl Shape {
    /// The regions on the page, which has `w` by `h` pixels.
    pub fn regions(&self, w: usize, h: usize) -> Vec<Region> {
        clean::clean(regions(&self.found, w, h))
    }

    /// The labels and corners of the regions.
    pub fn corners(&self) -> impl Iterator<Item = (Label, &Quad)> {
        self.found.iter().map(|found| (found.label, &found.quad))
    }

    /// The regions after the page was changed, with `place` giving the new
    /// corners. Regions without new corners are left out.
    pub fn moved(&self, place: impl Fn(&Quad) -> Option<Quad>, w: usize, h: usize) -> Vec<Region> {
        // Which images count depends on the shapes of all candidates.
        let found = if self.candidates.iter().any(Candidate::may_be_image) {
            let candidates = self.candidates.iter().filter(|c| c.may_count());
            let candidates: Vec<Candidate> = candidates.filter_map(|c| Some(c.moved(place(&c.quad)?))).collect();
            decode::decode(&candidates, &Order { relative: &self.relative, successor: &self.successor, n: self.n })
        } else {
            let found = self.found.iter();
            found.filter_map(|f| Some(Found { label: f.label, score: f.score, quad: place(&f.quad)? })).collect()
        };
        clean::clean(regions(&found, w, h))
    }
}

/// The regions as they are on the page, with those outside of it left out.
fn regions(found: &[Found], w: usize, h: usize) -> Vec<Region> {
    let within = |v: f64, size: usize| (v as i64).clamp(0, size as i64);
    let region = |(at, found): (usize, &Found)| {
        let [x0, y0, x1, y1] = found.bbox();
        let bbox = [within(x0.floor(), w), within(y0.floor(), h), within(x1.ceil(), w), within(y1.ceil(), h)];
        let score = pyext::round_n(f64::from(found.score), 4);
        (bbox[2] > bbox[0] && bbox[3] > bbox[1]).then_some(Region { label: found.label, score, bbox, index: at + 1 })
    };
    found.iter().enumerate().filter_map(region).collect()
}
