//! Formulas of Office files as LaTeX: those that Word writes, and those of
//! MathType in its own files and in pictures.

mod data;
mod mtef;
mod mtef3;
mod mtef5;
mod object;
mod omml;
pub mod picture;

pub use mtef::{decode as mathtype, from_native, from_object};
pub use object::{Objects, is_equation};
pub use omml::{NS as OMML, checked as checked_omml, latex as omml};

/// Something is larger than it may be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit(pub String);

fn lookup<T: Copy>(table: &[(u32, T)], code: u32) -> Option<T> {
    table.binary_search_by_key(&code, |entry| entry.0).ok().map(|at| table[at].1)
}

/// What a table has for a text of one character.
fn lookup_text<T: Copy>(table: &[(u32, T)], text: &str) -> Option<T> {
    let mut chars = text.chars();
    let c = chars.next().filter(|_| chars.next().is_none())?;
    lookup(table, c as u32)
}
