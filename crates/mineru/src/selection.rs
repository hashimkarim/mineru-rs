//! Which pages of a PDF to convert: the port of `document/page_range.py` and
//! of the part of `document/pdf/pdfium.py` that takes them out of the file.

use pdfdoc::Document;
use pyext::log::Logger;
use pyext::re;

use crate::error::{Code, Error, Result};

const LOG: Logger = Logger("mineru");

/// Page numbers from 1. Those that count from the end of the file are
/// negative.
pub type Range = (i64, i64);

/// The pages to convert, as given: `1-5,8,r3-r1`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection {
    given: String,
    /// `None` for all pages.
    ranges: Option<Vec<Range>>,
}

/// Some pages of a file, as a file of their own.
pub struct Selected {
    pub data: Vec<u8>,
    /// The numbers that they have in the whole file, from 0.
    pub pages: Vec<usize>,
    /// Those that were asked for but cannot be read.
    pub broken: Vec<usize>,
}

fn number(text: &str) -> i64 {
    let digits = text.trim_start_matches('r');
    // Longer numbers are past the end of any file.
    let value = digits.get(..18).unwrap_or(digits).parse().unwrap_or(i64::MAX);
    if text.starts_with('r') { -value } else { value }
}

impl Selection {
    pub fn parse(given: &str) -> Result<Self> {
        let mut out = Self { given: given.into(), ranges: None };
        let text = pyext::strip(given);
        if text.is_empty() || text == "all" {
            return Ok(out);
        }
        let mut ranges = Vec::new();
        for part in text.split(',') {
            let found = re!(r"\A(r?[1-9][0-9]*)(?:\s*-\s*(r?[1-9][0-9]*))?\Z").captures(pyext::strip(part));
            let found = found.ok_or_else(|| out.error("expected a page, an inclusive range, or 'all'"))?;
            let start = number(&found[1]);
            let end = found.get(2).map_or(start, |end| number(end.as_str()));
            if (start > 0) == (end > 0) && start > end {
                return Err(out.error("reversed ranges are not supported"));
            }
            ranges.push((start, end));
        }
        out.ranges = Some(ranges);
        Ok(out)
    }

    /// As it was given.
    pub fn given(&self) -> &str {
        &self.given
    }

    /// Whether nothing was asked for, not even `all`.
    pub fn is_empty(&self) -> bool {
        pyext::strip(&self.given).is_empty()
    }

    /// As it is written most simply: `1-5,8` for `4-5,1-4,8`. Pages that count
    /// from the end keep their order.
    pub fn normalized(&self) -> String {
        let Some(ranges) = &self.ranges else { return if self.is_empty() { String::new() } else { "all".into() } };
        let mut ranges = ranges.clone();
        if ranges.iter().all(|(start, end)| *start > 0 && *end > 0) {
            ranges.sort_unstable();
            ranges.dedup_by(|next, last| {
                let touches = next.0 <= last.1.saturating_add(1);
                if touches {
                    last.1 = last.1.max(next.1);
                }
                touches
            });
        }
        let page = |page: i64| if page > 0 { page.to_string() } else { format!("r{}", page.unsigned_abs()) };
        let write = |(start, end): &Range| {
            if start == end { page(*start) } else { format!("{}-{}", page(*start), page(*end)) }
        };
        ranges.iter().map(write).collect::<Vec<_>>().join(",")
    }

    fn error(&self, reason: &str) -> Error {
        Error::new(Code::PageRangeInvalid, format!("Invalid page range '{}': {reason}", self.given))
    }

    /// The ranges as given, if none of them counts from the end.
    pub fn absolute(&self) -> Option<Vec<Range>> {
        let ranges = self.ranges.as_ref()?;
        ranges.iter().all(|(start, end)| *start > 0 && *end > 0).then(|| ranges.clone())
    }

    /// The ranges in a file with `count` pages, in the order as given.
    pub fn resolve(&self, count: i64) -> Result<Vec<Range>> {
        if count <= 0 {
            return Err(self.error("document has no available pages"));
        }
        let Some(ranges) = &self.ranges else { return Ok(vec![(1, count)]) };
        let mut out = Vec::new();
        for (start, end) in ranges {
            let place = |page: i64| if page > 0 { page } else { count + page + 1 };
            let (start, end) = (place(*start), place(*end));
            if start > end {
                return Err(self.error("reversed ranges are not supported"));
            }
            if start.max(1) <= end.min(count) {
                out.push((start.max(1), end.min(count)));
            }
        }
        if out.is_empty() {
            return Err(self.error("selection does not contain any available pages"));
        }
        Ok(out)
    }

    /// The pages from 0 of a file with `count` pages, in their order. `None`
    /// for all of them.
    fn pages(&self, count: usize) -> Result<Option<Vec<usize>>> {
        if self.ranges.is_none() {
            return Ok(None);
        }
        let mut is_chosen = vec![false; count];
        for (start, end) in self.resolve(count as i64)? {
            is_chosen[start as usize - 1..end as usize].fill(true);
        }
        let pages: Vec<usize> = (0..count).filter(|page| is_chosen[*page]).collect();
        Ok((pages.len() < count).then_some(pages))
    }

    /// Takes the pages out of a file. `None` if it is all of them.
    pub fn take(&self, document: &Document) -> Result<Option<Selected>> {
        let Some(pages) = self.pages(document.page_count())? else { return Ok(None) };
        // A copy without a form environment, as that changes pages.
        let pdf = pdfdoc::library()?.open_bytes(document.data().to_vec(), None)?;
        match pdf.copy_pages(&pages) {
            Ok(data) if !data.is_empty() => return Ok(Some(Selected { data, pages, broken: Vec::new() })),
            Ok(_) => LOG.warning("PDFium wrote an empty file; trying again without broken pages"),
            Err(e) => LOG.warning(&format!("{e}; trying again without broken pages")),
        }
        let (pages, broken): (Vec<usize>, Vec<usize>) = pages.into_iter().partition(|page| pdf.page(*page).is_ok());
        let data = if pages.is_empty() { None } else { pdf.copy_pages(&pages).ok().filter(|data| !data.is_empty()) };
        let failed = || Error::new(Code::FileCorrupted, "Unable to extract the requested PDF pages");
        Ok(Some(Selected { data: data.ok_or_else(failed)?, pages, broken }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages(given: &str, count: usize) -> Option<Vec<usize>> {
        Selection::parse(given).unwrap().pages(count).unwrap()
    }

    #[test]
    fn ranges() {
        assert_eq!(pages("", 3), None);
        assert_eq!(pages(" all ", 3), None);
        assert_eq!(pages("2-9,1", 3), None);
        assert_eq!(pages("5 - 6, 2,r1,2-3", 9), Some(vec![1, 2, 4, 5, 8]));
        assert_eq!(pages("r3-2", 4), Some(vec![1]));
        assert_eq!(pages("r99999999999999999999999-1", 4), Some(vec![0]));
    }

    #[test]
    fn the_usual_form() {
        let normal = |given| Selection::parse(given).unwrap().normalized();
        assert_eq!(normal("8, 4 - 5,1-3,2"), "1-5,8");
        assert_eq!(normal("8,r3-r1,2-r1,8"), "8,r3-r1,2-r1,8");
        assert_eq!([normal("all"), normal(" ")], ["all", ""]);
    }

    #[test]
    fn what_is_no_range() {
        for given in ["0", "3-1", "r1-r2", "1~2", "-1", "1,,2", "ALL", "1-", "٣"] {
            assert!(Selection::parse(given).is_err(), "{given}");
        }
        for given in ["r1-1", "7"] {
            assert!(Selection::parse(given).unwrap().pages(4).is_err(), "{given}");
        }
    }
}
