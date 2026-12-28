//! Names of places in documents: the port of `locators.py` and of the
//! locators that `content_read_svc.py` reads.

use std::fmt;

use blocks::document::Tier;
use mineru::selection::Selection;
use pyext::re;

use crate::fault::{Fault, Result};
use crate::pages::Pages;

/// A place in a document: a page, a block of it, or a character in that.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub document: String,
    pub tier: Tier,
    /// From 1.
    pub page: i64,
    /// From 1.
    pub block: Option<i64>,
    /// In code points.
    pub offset: Option<i64>,
}

impl Place {
    pub fn page(document: &str, tier: Tier, page: i64) -> Self {
        Self { document: document.into(), tier, page, block: None, offset: None }
    }

    pub fn block(&self, block: i64) -> Self {
        Self { block: Some(block), offset: None, ..self.clone() }
    }

    pub fn at(&self, offset: usize) -> Self {
        Self { offset: Some(offset as i64), ..self.clone() }
    }

    /// Reads where a text goes on. `None` for nothing.
    pub fn read(text: Option<&str>) -> Result<Option<Self>> {
        let Some(text) = text.filter(|text| !text.is_empty()) else { return Ok(None) };
        let wrong = || Fault::new("invalid_locator", format!("Invalid doclib content cursor: {text}")).at("after");
        let found = re!(
            r"^doc:([0-9a-fA-F]+)/tier:(flash|basic|standard|advanced)/page:([1-9][0-9]*)(?:/block:([1-9][0-9]*)(?:/char:(0|[1-9][0-9]*))?)?$"
        )
        .captures(text)
        .ok_or_else(wrong)?;
        let number = |at: usize| found.get(at).map(|part| part.as_str().parse().map_err(|_| wrong())).transpose();
        Ok(Some(Self {
            document: found[1].into(),
            tier: Tier::named(&found[2]).ok_or_else(wrong)?,
            page: number(3)?.ok_or_else(wrong)?,
            block: number(4)?,
            offset: number(5)?,
        }))
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "doc:{}/tier:{}/page:{}", self.document, self.tier.name(), self.page)?;
        if let Some(block) = self.block {
            write!(f, "/block:{block}")?;
        }
        if let Some(offset) = self.offset {
            write!(f, "/char:{offset}")?;
        }
        Ok(())
    }
}

/// What a reader asks for: a document, pages of it, or a place on one.
#[derive(Clone, Debug, PartialEq)]
pub struct Locator {
    pub document: String,
    pub tier: Option<Tier>,
    /// Pages as they were written.
    pages: Option<String>,
    /// They are written as a set, even if it has one page.
    pub is_set: bool,
    pub block: Option<i64>,
    pub offset: Option<i64>,
}

fn wrong(message: impl Into<String>) -> Fault {
    Fault::new("invalid_locator", message).at("locator")
}

impl Locator {
    pub fn read(text: &str) -> Result<Self> {
        let invalid = || wrong(format!("Invalid doclib locator: {text}"));
        let found = re!(
            r"^doc:([0-9a-fA-F]+)(?:/tier:(flash|basic|standard|advanced)(?:/page:([^/]+)(?:/block:([1-9][0-9]*)(?:/char:(0|[1-9][0-9]*))?)?)?)?$"
        )
        .captures(text)
        .ok_or_else(invalid)?;
        let part = |at: usize| found.get(at).map(|part| part.as_str());
        let number = |at: usize| part(at).map(|part| part.parse().map_err(|_| invalid())).transpose();
        let pages = part(3);
        if let Some(pages) = pages {
            if pyext::strip(pages).is_empty() {
                return Err(wrong("Page selection cannot be empty."));
            }
            Selection::parse(pages).map_err(|e| wrong(Fault::from(e).message))?;
        }
        Ok(Self {
            document: found[1].into(),
            tier: part(2).and_then(Tier::named),
            is_set: pages.is_some_and(|pages| pyext::strip(pages) == "all" || pages.contains([',', '-'])),
            pages: pages.map(Into::into),
            block: number(4)?,
            offset: number(5)?,
        })
    }

    /// The pages in a document with `count` of them, if some are named.
    pub fn pages(&self, count: Option<i64>) -> Result<Option<Pages>> {
        let Some(pages) = &self.pages else { return Ok(None) };
        let count = count.filter(|count| *count > 0);
        if count.is_none() && Selection::parse(pages)?.absolute().is_none() {
            return Err(wrong("Cannot resolve all/rN because the document page count is unavailable."));
        }
        Pages::resolve(pages, count.unwrap_or(1)).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places() {
        let text = "doc:0a1/tier:basic/page:3/block:2/char:0";
        let place = Place::read(Some(text)).unwrap().unwrap();
        assert_eq!((place.page, place.block, place.offset), (3, Some(2), Some(0)));
        assert_eq!(place.to_string(), text);
        assert_eq!(Place::read(Some("")), Ok(None));
        for text in
            ["doc:0a1", "doc:0a1/tier:basic/page:0", "doc:0a1/tier:basic/page:1/char:2", "doc:x/tier:basic/page:1"]
        {
            assert_eq!(Place::read(Some(text)).unwrap_err().code, "invalid_locator");
        }
    }

    #[test]
    fn locators() {
        let read = |text: &str| Locator::read(text).unwrap();
        assert!(read("doc:0a1").pages(Some(4)).unwrap().is_none());
        let set = read("doc:0a1/tier:flash/page:r2-r1");
        assert!(set.is_set && set.pages(None).is_err());
        assert_eq!(set.pages(Some(4)).unwrap().unwrap().to_string(), "3-4");
        assert!(!read("doc:0a1/tier:flash/page:2").is_set && read("doc:0a1/tier:flash/page: all ").is_set);
        assert!(Locator::read("doc:0a1/tier:flash/page: ").is_err() && Locator::read("doc:0a1/page:1").is_err());
    }
}
