//! Fonts for the texts of a drawing. They are kept until it is done.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use glyphs::{Face, Style};

use crate::shape::Font;
use crate::{Error, Result};

/// Letters have no height above this.
const MOST: f64 = 4096.0;

type Key = (String, u32, i32, bool, i32);

thread_local! {
    static FACES: RefCell<HashMap<Key, Rc<Face>>> = RefCell::default();
}

/// Fonts are read anew for the next drawing.
pub fn forget() {
    FACES.take();
}

pub fn load(font: &Font, size: f64) -> Rc<Face> {
    let size = size.clamp(1.0, MOST) as u32;
    let key = (font.name.clone(), size, font.weight, font.is_italic, font.charset);
    FACES.with_borrow_mut(|faces| {
        let face = faces.entry(key).or_insert_with(|| {
            let Font { name, weight, is_italic, charset, .. } = font;
            let style = Style { name, weight: *weight, is_italic: *is_italic, charset: *charset };
            Rc::new(glyphs::find(&style, size))
        });
        Rc::clone(face)
    })
}

/// How far a text moves the place of the next one, in the units of its font.
pub fn length(font: &Font, text: &str) -> Result<f64> {
    if text.is_empty() {
        return Ok(0.0);
    }
    let height = if font.height == 0.0 { 12.0 } else { font.height.abs() };
    let face = load(font, pyext::round0(height));
    let mut length = face.length(text);
    if font.width != 0.0 {
        length *= font.width.abs() / face.length("0").max(1e-9);
    }
    if length.is_finite() { Ok(length.max(0.0)) } else { Err(Error::Limit("a text is too long")) }
}

/// Characters that end a line or that XML cannot have.
pub fn is_unsafe(c: char) -> bool {
    matches!(c, '\0'..='\x08' | '\x0a'..='\x1f' | '\u{85}' | '\u{2029}' | '\u{fffe}' | '\u{ffff}')
}

pub fn clean(text: &str) -> Cow<'_, str> {
    if text.contains(is_unsafe) { text.replace(is_unsafe, "").into() } else { text.into() }
}
