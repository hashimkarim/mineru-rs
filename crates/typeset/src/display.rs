//! Formulas on lines of their own, with their numbers.

use std::rc::Rc;

use crate::Formula;
use crate::canvas::Canvas;

/// A formula and its number at the right edge.
#[derive(Clone, Debug)]
pub struct Display {
    formula: Rc<Formula>,
    tag: Option<Rc<Formula>>,
    /// The size of the letters that both were made for.
    pub size: f64,
    pub width: f64,
    pub height: f64,
    scale: f64,
    tag_scale: f64,
    place: (f64, f64),
    tag_place: (f64, f64),
}

impl Display {
    pub(crate) const BEFORE: f64 = 5.0;
    pub(crate) const AFTER: f64 = 7.0;

    pub fn new(formula: Rc<Formula>, tag: Option<Rc<Formula>>, size: f64) -> Display {
        let (width, height) = (formula.width, formula.height);
        let place = (0.0, 0.0);
        Display { formula, tag, size, width, height, scale: 1.0, tag_scale: 1.0, place, tag_place: place }
    }

    /// Makes it fit into a width, and into a height if there is one, with
    /// letters no larger than `size`.
    pub fn fit(&mut self, width: f64, size: f64, most: Option<f64>) {
        self.width = width.max(0.001);
        let scale = size / self.size;
        let (mut gap, mut tag_scale, mut tag_width) = (0.0, scale, 0.0);
        if let Some(tag) = &self.tag {
            gap = size;
            tag_scale = scale.min(self.width / tag.width);
            tag_width = tag.width * tag_scale;
        }
        let is_below = self.tag.is_some() && (tag_width > self.width * 0.4 || self.width - tag_width - gap < size);
        let room = if is_below { self.width } else { (self.width - tag_width - gap).max(0.001) };
        let scale = scale.min(room / self.formula.width);
        self.place(scale, tag_scale, gap, is_below);
        let Some(most) = most.filter(|most| self.height > *most) else { return };
        let most = most.max(0.001);
        self.place(0.0, tag_scale, gap, is_below);
        if self.height >= most {
            let ratio = most / self.height.max(0.001) * 0.5;
            tag_scale *= ratio;
            gap *= ratio;
        }
        let (mut low, mut high) = (0.0, scale);
        for _ in 0..40 {
            let middle = (low + high) / 2.0;
            self.place(middle, tag_scale, gap, is_below);
            if self.height <= most {
                low = middle;
            } else {
                high = middle;
            }
        }
        self.place(low, tag_scale, gap, is_below);
    }

    fn place(&mut self, scale: f64, tag_scale: f64, gap: f64, is_below: bool) {
        (self.scale, self.tag_scale) = (scale, tag_scale);
        let formula = &self.formula;
        let (width, height) = (formula.width * scale, formula.height * scale);
        let (mut x, mut y) = (((self.width - width) / 2.0).max(0.0), 0.0);
        self.height = height;
        if let Some(tag) = &self.tag {
            let (tag_width, tag_height) = (tag.width * tag_scale, tag.height * tag_scale);
            let tag_x = self.width - tag_width;
            let mut tag_y = 0.0;
            if is_below {
                y = tag_height + gap;
            } else {
                x = x.min(tag_x - gap - width).max(0.0);
                if formula.is_multiline {
                    tag_y = (height - tag_height) / 2.0;
                } else {
                    tag_y = (formula.descent + formula.axis) * scale;
                    tag_y -= (tag.descent + tag.axis) * tag_scale;
                }
                y = (-tag_y).max(0.0);
                tag_y += y;
            }
            self.tag_place = (tag_x, tag_y);
            self.height = (y + height).max(tag_y + tag_height);
        }
        self.place = (x, y);
    }

    pub(crate) fn draw(&self, canvas: &mut Canvas) {
        canvas.formula(&self.formula, self.place.0, self.place.1, self.scale);
        if let Some(tag) = &self.tag {
            canvas.formula(tag, self.tag_place.0, self.tag_place.1, self.tag_scale);
        }
    }
}
