//! Lays out LaTeX formulas as shapes, as ziamath and ziafont do for the PDF
//! writer of DocVortex.

mod font;
mod layout;
mod style;

use std::rc::Rc;

pub use font::Font;
use font::{Length, UNITS};

/// The formula cannot be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;

type Result<T> = std::result::Result<T, Failed>;

/// A step of a path, with y downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move(f64, f64),
    Line(f64, f64),
    /// Two control points and the end.
    Curve([f64; 6]),
    Close,
}

/// The colours of a shape, as written.
#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub width: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Group(Vec<Shape>),
    Path(Vec<Step>, Paint),
    /// x, y, width and height.
    Rect([f64; 4], Paint),
}

/// A formula that was laid out.
#[derive(Clone, Debug)]
pub struct Drawing {
    pub shapes: Rc<Vec<Shape>>,
    /// The left and upper edge.
    pub origin: (f64, f64),
    pub width: f64,
    pub height: f64,
    /// How far the line for fractions is above the base line.
    pub axis: f64,
}

/// The formula in black or in the given colour.
pub fn draw(font: &Font, latex: &str, is_block: bool, size: f64, color: &str) -> Result<Drawing> {
    let markup = texmath::drawable(latex, is_block).map_err(|_| Failed)?;
    let mut math = layout::Element::read(&xml::parse(markup.as_bytes()).map_err(|_| Failed)?);
    if is_block {
        math.show_small_parts(true);
    }
    math.set("mathcolor", color);
    math.spread_styles();
    let (bounds, shapes) = layout::lay_out(font, math, size)?;
    let origin = (short(bounds.xmin), short(-bounds.ymax));
    let (width, height) = (short(bounds.width()), short(bounds.ymax - bounds.ymin));
    if [origin.0, origin.1, width, height].iter().any(|value| !value.is_finite()) || width <= 0.0 || height <= 0.0 {
        return Err(Failed);
    }
    let axis = size * font.length(Length::Axis) / UNITS;
    Ok(Drawing { shapes: Rc::new(shapes), origin, width, height, axis })
}

/// A number after it was written to an SVG file.
fn short(value: f64) -> f64 {
    pyext::round_n(value, 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas() {
        let font = Font::new();
        let size = |latex: &str| draw(&font, latex, false, 10.5, "black").map(|d| (d.width, d.height));
        assert!(size("x^2").is_ok());
        assert_eq!(size(r"\text{}"), Err(Failed));
        assert!(
            draw(&font, r"\begin{aligned}a&=\sum_{i=1}^n\frac{1}{i}\\b&=\sqrt[3]{2}\end{aligned}", true, 12.0, "red")
                .is_ok()
        );
        // Many groups in one another would take time without end.
        assert_eq!(size(&format!("{}x{}", "{".repeat(60), "}".repeat(60))), Err(Failed));
    }
}
