//! PP-DocLayoutV4: what is where on a page, in reading order. The port of
//! `model/layout/pp_doclayout_v4_{base,onnx}.py`.

mod clean;
mod decode;

use std::path::Path;

use imgops::{Rgb, resize_lanczos};

use crate::{Input, Result, Session, Tensor};
use decode::Raw;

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
        Ok(Self { session: Session::open(path)? })
    }

    /// The regions of each page.
    pub fn read(&self, pages: &[&Rgb]) -> Result<Vec<Vec<Region>>> {
        if pages.is_empty() {
            return Ok(Vec::new());
        }
        let raw = self.run(pages)?;
        Ok(raw.into_iter().zip(pages).map(|(raw, page)| clean::clean(regions(&raw, page))).collect())
    }

    fn run(&self, pages: &[&Rgb]) -> Result<Vec<Raw>> {
        let n = pages.len();
        let mut image = Tensor::zeros(&[n, 3, SIDE, SIDE]);
        for (page, slot) in pages.iter().zip(image.data.as_chunks_mut::<{ 3 * SIDE * SIDE }>().0) {
            let small = resize_lanczos(page, SIDE, SIDE);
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
        let (relative, successor) = (out.f32(3), out.f32(4));
        let mut at = 0;
        (0..n)
            .map(|page| {
                let count = counts.data[page] as usize;
                let rows = &boxes.data[at * 10..(at + count) * 10];
                at += count;
                let queries = &queries.at(page)[..count];
                decode::decode(rows, queries, relative.at(page), successor.at(page), relative.shape[1])
            })
            .collect()
    }
}

/// The regions as they are on the page, with those outside of it left out.
fn regions(raw: &Raw, page: &Rgb) -> Vec<Region> {
    let within = |v: f64, size: usize| (v as i64).clamp(0, size as i64);
    let region = |(at, found): (usize, &decode::Found)| {
        let [x0, y0, x1, y1] = found.bbox.map(f64::from);
        let bbox = [
            within(x0.floor(), page.w),
            within(y0.floor(), page.h),
            within(x1.ceil(), page.w),
            within(y1.ceil(), page.h),
        ];
        let score = pyext::round_n(f64::from(found.score), 4);
        (bbox[2] > bbox[0] && bbox[3] > bbox[1]).then_some(Region { label: found.label, score, bbox, index: at + 1 })
    };
    raw.found.iter().enumerate().filter_map(region).collect()
}
