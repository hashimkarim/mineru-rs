//! Sets of pages: the port of `document/page_range.py`, as far as a library
//! needs it.

use std::fmt;

use mineru::selection::Selection;

use crate::fault::{Fault, Result};

/// Page numbers from 1, as ranges in their order that do not touch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pages(Vec<(i64, i64)>);

impl Pages {
    fn new(mut ranges: Vec<(i64, i64)>) -> Self {
        ranges.sort_unstable();
        ranges.dedup_by(|next, last| {
            let touches = next.0 <= last.1.saturating_add(1);
            if touches {
                last.1 = last.1.max(next.1);
            }
            touches
        });
        Self(ranges)
    }

    pub fn range(first: i64, last: i64) -> Self {
        Self(if first <= last { vec![(first, last)] } else { Vec::new() })
    }

    pub fn of(numbers: impl IntoIterator<Item = i64>) -> Self {
        Self::new(numbers.into_iter().map(|number| (number, number)).collect())
    }

    /// Reads what a batch has, where nothing counts from the end.
    pub fn read(text: &str) -> Result<Self> {
        if pyext::strip(text).is_empty() {
            return Ok(Self::default());
        }
        let ranges = Selection::parse(&text.replace('~', "-"))?.absolute();
        ranges.map(Self::new).ok_or_else(|| {
            let message = format!("Invalid page range '{text}': page count is required to resolve all/rN");
            Fault::new("page_range_invalid", message).at("page_range")
        })
    }

    /// What was asked for of a file with `count` pages.
    pub fn resolve(text: &str, count: i64) -> Result<Self> {
        Ok(Self::new(Selection::parse(text)?.resolve(count)?))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn count(&self) -> i64 {
        self.0.iter().map(|(first, last)| last - first + 1).sum()
    }

    pub fn first(&self) -> Option<i64> {
        self.0.first().map(|range| range.0)
    }

    pub fn last(&self) -> Option<i64> {
        self.0.last().map(|range| range.1)
    }

    pub fn has(&self, page: i64) -> bool {
        self.0.iter().any(|(first, last)| (*first..=*last).contains(&page))
    }

    pub fn iter(&self) -> impl Iterator<Item = i64> {
        self.0.iter().flat_map(|(first, last)| *first..=*last)
    }

    /// Each range as a set of its own.
    pub fn parts(&self) -> Vec<Self> {
        self.0.iter().map(|range| Self(vec![*range])).collect()
    }

    pub fn with(&self, other: &Self) -> Self {
        Self::new([&self.0[..], &other.0].concat())
    }

    pub fn without(&self, other: &Self) -> Self {
        let mut left = self.0.clone();
        for (first, last) in &other.0 {
            left = left
                .into_iter()
                .flat_map(|(a, b)| [(a, b.min(first - 1)), (a.max(last + 1), b)])
                .filter(|(a, b)| a <= b)
                .collect();
        }
        Self::new(left)
    }

    pub fn common(&self, other: &Self) -> Self {
        self.without(&self.without(other))
    }

    pub fn covers(&self, other: &Self) -> bool {
        other.without(self).is_empty()
    }
}

impl fmt::Display for Pages {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (number, (first, last)) in self.0.iter().enumerate() {
            let comma = if number > 0 { "," } else { "" };
            if first == last { write!(f, "{comma}{first}")? } else { write!(f, "{comma}{first}-{last}")? }
        }
        Ok(())
    }
}

/// As it is written most simply; `None` if nothing was asked for.
pub fn normalized(text: Option<&str>) -> Result<Option<String>> {
    Ok(Some(Selection::parse(text.unwrap_or_default())?.normalized()).filter(|text| !text.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Pages {
        Pages::read(text).unwrap()
    }

    #[test]
    fn sets_of_pages() {
        assert_eq!(read("4-5,1-3, 9").to_string(), "1-5,9");
        assert_eq!(read("1-9").without(&read("2-3,7")).to_string(), "1,4-6,8-9");
        assert_eq!(read("1-9").common(&read("8-12")).to_string(), "8-9");
        assert!(read("1-9").covers(&read("2,9")) && !read("1-9").covers(&read("9-10")));
        assert_eq!(read("2~4").count(), 3);
        assert!(Pages::read("r1").is_err() && Pages::read("all").is_err() && read(" ").is_empty());
        assert_eq!(Pages::resolve("r2-r1,1", 5).unwrap().to_string(), "1,4-5");
        assert_eq!(Pages::resolve("", 5).unwrap().to_string(), "1-5");
        assert!(Pages::resolve("6", 5).is_err() && Pages::resolve("", 0).is_err());
    }
}
