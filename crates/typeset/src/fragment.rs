//! Pieces of text that look the same all through.

use std::rc::Rc;

use crate::{Color, Font, Formula};

/// How text looks and where it leads.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub font: Font,
    pub size: f64,
    pub color: Color,
    /// How far the text is above the line.
    pub rise: f64,
    pub marks: Vec<Mark>,
    pub links: Vec<Link>,
}

/// A line under or through text. The number tells lines of a paragraph apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub number: usize,
    pub is_strike: bool,
    pub rise: f64,
}

/// An address, or `#` and the name of a place in the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub number: usize,
    pub to: String,
}

#[derive(Clone, Debug)]
pub enum Kind {
    Text,
    /// The end of a line.
    Break,
    Picture(Picture),
    /// A place that links lead to.
    Anchor(String),
}

/// A formula in a line of text.
#[derive(Clone, Debug)]
pub struct Picture {
    pub formula: Rc<Formula>,
    pub width: f64,
    pub height: f64,
    /// How far its lower edge is above the line.
    pub shift: f64,
    /// Width, height and shift before it was made to fit a line.
    natural: Option<(f64, f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Fragment {
    pub look: Rc<Look>,
    pub kind: Kind,
    /// Empty for all but text.
    pub text: String,
}

impl Look {
    pub fn new(font: Font, size: f64, color: Color) -> Look {
        Look { font, size, color, rise: 0.0, marks: Vec::new(), links: Vec::new() }
    }
}

impl Picture {
    pub fn new(formula: Rc<Formula>) -> Picture {
        let (width, height, shift) = (formula.width, formula.height, -formula.descent);
        Picture { formula, width, height, shift, natural: None }
    }

    pub(crate) fn natural(&self) -> Picture {
        match self.natural {
            Some((width, height, shift)) => Picture { width, height, shift, natural: None, ..self.clone() },
            None => self.clone(),
        }
    }

    /// Smaller if it is wider than a line.
    pub(crate) fn fitted(&self, width: f64) -> Option<Picture> {
        if !(0.0 < width && width < self.width) {
            return None;
        }
        let scale = width / self.width;
        let natural = Some((self.width, self.height, self.shift));
        let (height, shift) = (self.height * scale, self.shift * scale);
        Some(Picture { width, height, shift, natural, ..self.clone() })
    }
}

impl Fragment {
    pub fn text(look: Rc<Look>, text: impl Into<String>) -> Fragment {
        Fragment { look, kind: Kind::Text, text: text.into() }
    }

    pub fn line_end(look: Rc<Look>) -> Fragment {
        Fragment { look, kind: Kind::Break, text: String::new() }
    }

    pub fn picture(look: Rc<Look>, picture: Picture) -> Fragment {
        Fragment { look, kind: Kind::Picture(picture), text: String::new() }
    }

    /// A place that links lead to.
    pub fn anchor(look: Rc<Look>, name: String) -> Fragment {
        Fragment { look, kind: Kind::Anchor(name), text: String::new() }
    }

    pub fn is_picture(&self) -> bool {
        matches!(self.kind, Kind::Picture(_))
    }

    pub(crate) fn with_text(&self, text: impl Into<String>) -> Fragment {
        Fragment { text: text.into(), ..self.clone() }
    }

    pub(crate) fn is_text(&self) -> bool {
        matches!(self.kind, Kind::Text)
    }

    pub(crate) fn is_break(&self) -> bool {
        matches!(self.kind, Kind::Break)
    }

    /// Whether it is a picture or a place, not text.
    pub(crate) fn is_object(&self) -> bool {
        matches!(self.kind, Kind::Picture(_) | Kind::Anchor(_))
    }

    pub(crate) fn as_picture(&self) -> Option<&Picture> {
        match &self.kind {
            Kind::Picture(picture) if picture.width != 0.0 => Some(picture),
            _ => None,
        }
    }

    /// Whether both can be shown as one.
    pub(crate) fn is_like(&self, other: &Fragment) -> bool {
        self.is_text() && other.is_text() && (Rc::ptr_eq(&self.look, &other.look) || self.look == other.look)
    }

    pub(crate) fn width(&self, text: &str) -> f64 {
        self.look.font.width(text, self.look.size)
    }

    /// How far it reaches above and below the line. Pictures count only in
    /// lines whose height follows what is in them.
    pub(crate) fn reach(&self, has_pictures: bool) -> (f64, f64) {
        match self.as_picture() {
            Some(picture) if has_pictures => (picture.shift + picture.height, picture.shift),
            _ => self.look.font.reach(self.look.size),
        }
    }
}
