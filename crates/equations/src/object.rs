//! Formulas that are objects of MathType, and those that Word saves next to
//! a picture for older versions.

use std::collections::HashMap;

use sha2::{Digest, Sha256};
use xml::tree::Tree;

use crate::{Limit, OMML, mtef, omml};

const MAX_ENTRY: usize = 128 << 20;
const MAX_TOTAL: usize = 128 << 20;
const COMPOUND: &[u8] = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1";
/// The format of Word 2003.
const WORD: &str = "http://schemas.microsoft.com/office/word/2003/wordml";
/// What cannot be in a formula.
const FORBIDDEN: [&str; 8] = ["annotation", "endnote", "footnote", "ftr", "hdr", "pict", "textbox", "txbxContent"];

/// Whether an object with this program name is a formula.
pub fn is_equation(program: &str) -> bool {
    let program = pyext::casefold(pyext::strip(program));
    program == "equation" || program.strip_prefix("equation.").is_some_and(|version| !version.is_empty())
}

/// Reads the formulas of a document, and remembers them.
#[derive(Default)]
pub struct Objects {
    known: HashMap<[u8; 32], Option<String>>,
    bytes: usize,
}

impl Objects {
    fn remember(
        &mut self,
        data: &[u8],
        read: impl FnOnce(&[u8]) -> Result<Option<String>, Limit>,
    ) -> Result<Option<String>, Limit> {
        if data.len() > MAX_ENTRY {
            return Err(Limit("a formula is too large".into()));
        }
        let key = Sha256::digest(data).into();
        if let Some(known) = self.known.get(&key) {
            return Ok(known.clone());
        }
        if self.bytes + data.len() > MAX_TOTAL {
            return Err(Limit("the formulas are too large".into()));
        }
        self.bytes += data.len();
        let out = read(data)?;
        self.known.insert(key, out.clone());
        Ok(out)
    }

    /// The LaTeX of an object, if its program is one for formulas.
    pub fn formula(&mut self, data: &[u8], program: &str) -> Result<Option<String>, Limit> {
        if !is_equation(program) || (data.len() <= MAX_ENTRY && !data.starts_with(COMPOUND)) {
            return Ok(None);
        }
        self.remember(data, mtef::from_object)
    }

    /// The LaTeX of the attribute `equationxml` of a drawing.
    pub fn saved(&mut self, text: &str) -> Result<Option<String>, Limit> {
        if pyext::strip(text).is_empty() {
            return Ok(None);
        }
        self.remember(text.as_bytes(), |data| Ok(saved(data)))
    }
}

/// The formula of a whole document that has nothing else.
fn saved(data: &[u8]) -> Option<String> {
    let options = xml::Options { keeps_entities: true, ..xml::Options::default() };
    let document = xml::read(data, options).ok()?;
    if document.has_doctype || document.has_comments {
        return None;
    }
    let tree = Tree::from(document.root);
    let root = tree.root();
    if !root.is(WORD, "wordDocument") || root.below().any(|node| FORBIDDEN.contains(&node.name())) {
        return None;
    }
    let mut paragraphs = root.below().filter(|node| node.is(WORD, "p"));
    let paragraph = paragraphs.next().filter(|_| paragraphs.next().is_none())?;
    let mut blocks = paragraph.all(OMML, "oMathPara");
    let block = blocks.next().filter(|_| blocks.next().is_none())?;
    let mut formulas = root.below().filter(|node| node.is(OMML, "oMath"));
    let formula = formulas.next().filter(|_| formulas.next().is_none())?;
    if formula.parent() != Some(block) {
        return None;
    }
    omml::latex(formula)
}
