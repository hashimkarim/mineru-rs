//! Beautiful Soup over Python's `html.parser`.
//!
//! Marker passes nearly all HTML through `BeautifulSoup(html, "html.parser")`
//! and back to a string, so its output depends on how that pair treats broken
//! markup. This is not a standards-compliant HTML parser.

mod entities;
mod parser;
mod tree;
mod unescape;

pub use tree::{AttrValue, Id, NodeKind, Soup, StrKind};
pub use unescape::{html5, unescape};

/// `str(BeautifulSoup(html, "html.parser"))`.
pub fn normalize(html: &str) -> String {
    Soup::parse(html).to_string()
}
