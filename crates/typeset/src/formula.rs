//! Formulas as DocVortex puts them into PDF files.

use mathdraw::{Drawing, Font, Paint, Shape};

use crate::Color;

/// A formula with its size on the page.
#[derive(Clone, Debug)]
pub struct Formula {
    drawing: Drawing,
    pub width: f64,
    pub height: f64,
    /// How far it reaches above and below the line of the text.
    pub ascent: f64,
    pub descent: f64,
    pub axis: f64,
    pub is_multiline: bool,
}

impl Formula {
    /// Nothing if it cannot be drawn.
    pub fn new(font: &Font, latex: &str, is_block: bool, size: f64, color: &str) -> Option<Formula> {
        const MAX_LENGTH: usize = 20_000;
        if pyext::strip(latex).is_empty() || pyext::len(latex) > MAX_LENGTH {
            return None;
        }
        let drawing = mathdraw::draw(font, latex, is_block, size, color).ok()?;
        if !drawing.shapes.iter().all(has_colors) {
            return None;
        }
        let rows = pyext::re!(r"\\begin\s*\{(?:aligned|align\*?|gathered|gather\*?|split|eqnarray\*?)\}");
        let (width, height) = (drawing.width, drawing.height);
        Some(Formula {
            width,
            height,
            ascent: (-drawing.origin.1).max(0.0),
            descent: (drawing.origin.1 + height).max(0.0),
            axis: drawing.axis,
            is_multiline: rows.is_match(latex),
            drawing,
        })
    }

    pub fn shapes(&self) -> &[Shape] {
        &self.drawing.shapes
    }

    pub fn origin(&self) -> (f64, f64) {
        self.drawing.origin
    }

    pub(crate) fn drawing_height(&self) -> f64 {
        self.drawing.height
    }

    pub fn scaled(&self, factor: f64) -> Formula {
        let mut scaled = self.clone();
        for value in [&mut scaled.width, &mut scaled.height, &mut scaled.ascent, &mut scaled.descent, &mut scaled.axis]
        {
            *value *= factor;
        }
        scaled
    }
}

/// A colour as written in a formula: nothing for `none`.
pub fn color(text: &Option<String>) -> Option<Option<Color>> {
    match text {
        None => Some(None),
        Some(text) if pyext::casefold(pyext::strip(text)) == "none" => Some(None),
        Some(text) => Color::read(text).map(Some),
    }
}

fn has_colors(shape: &Shape) -> bool {
    match shape {
        Shape::Group(shapes) => shapes.iter().all(has_colors),
        Shape::Path(_, Paint { fill, stroke, .. }) | Shape::Rect(_, Paint { fill, stroke, .. }) => {
            color(fill).is_some() && color(stroke).is_some()
        }
    }
}
