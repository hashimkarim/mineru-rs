//! What is known about a whole document, and the JSON that MinerU writes for
//! it (`docvortex.middle`).

use cores::Content;

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::post::Page;

/// The MinerU that this is a port of.
pub const VERSION: &str = "4.5.6";

/// What a file says about itself. Counts are those of the whole file.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Properties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub identifiers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_application: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub producer_application: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_count: Option<usize>,
    /// What is counted: `physical`, `declared`, `slide`, `sheet`, …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_count_kind: Option<&'static str>,
    /// What could not be read.
    #[serde(skip)]
    pub damage: Vec<String>,
}

impl Properties {
    /// Reads a date, and notes if it is none.
    pub fn date(&mut self, value: &str) -> Option<String> {
        let read = date(value);
        if read.is_none()
            && let Some(value) = text(value)
        {
            self.damage.push(format!("not a date: {}", pyext::slice(&value, 0, 120)));
        }
        read
    }
}

/// A text without spaces around it; `None` if nothing is left.
pub fn text(value: &str) -> Option<String> {
    Some(pyext::strip(value).replace('\0', "")).filter(|text| !text.is_empty())
}

/// Several texts, each once.
pub fn values<'a>(values: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut out = Vec::new();
    for value in values.into_iter().filter_map(text) {
        if !out.contains(&value) {
            out.push(value);
        }
    }
    out
}

fn is_date(year: i64, month: i64, day: i64) -> bool {
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + i64::from(is_leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    (1..=9999).contains(&year) && (1..=days).contains(&day)
}

/// `date.fromisoformat`, for dates by month and day.
fn is_iso_date(text: &str) -> bool {
    let number = |at: usize, len: usize| text.get(at..at + len).and_then(|t| t.parse().ok()).unwrap_or(0);
    let has_form = |form: &str| {
        text.len() == form.len()
            && text.bytes().zip(form.bytes()).all(|(c, f)| if f == b'0' { c.is_ascii_digit() } else { c == f })
    };
    has_form("0000-00-00") && is_date(number(0, 4), number(5, 2), number(8, 2))
        || has_form("00000000") && is_date(number(0, 4), number(4, 2), number(6, 2))
}

/// `12`, `12:30`, `12:30:59`, `123059` or these with a fraction of a second.
fn is_clock(text: &str) -> bool {
    let re = pyext::re!(r"\A(\d\d)(?::(\d\d)(?::(\d\d)(?:[.,]\d+)?)?|(\d\d)(?:(\d\d)(?:[.,]\d+)?)?)?\Z");
    let Some(found) = re.captures(text) else { return false };
    let part = |i: usize| found.get(i).map_or(0, |m| m.as_str().parse().unwrap_or(99));
    part(1) < 24 && part(2).max(part(4)) < 60 && part(3).max(part(5)) < 60
}

/// `datetime.fromisoformat`, for text with a `T`.
fn is_iso_time(text: &str) -> bool {
    let Some((date, time)) = text.split_once('T') else { return false };
    let (clock, zone) = match time.rfind(['+', '-']) {
        Some(at) => (&time[..at], Some(&time[at + 1..])),
        None => (time, None),
    };
    is_iso_date(date) && is_clock(clock) && zone.is_none_or(is_clock)
}

/// A date as precise as it is given, with its time zone if it has one.
/// Understands the form of PDF files.
pub fn date(value: &str) -> Option<String> {
    let text = text(value)?;
    let text = if text.starts_with("D:") {
        let re = pyext::re!(r"\AD:(\d{4})(\d{2})?(\d{2})?(\d{2})?(\d{2})?(\d{2})?(Z|[+-]\d{2}'?(?:\d{2}'?)?)?\Z");
        let found = re.captures(&text)?;
        let part = |i: usize| found.get(i).map(|m| m.as_str());
        let mut out = part(1)?.to_string();
        for (i, before) in (2..).zip(["-", "-", "T", ":", ":"]) {
            if let Some(part) = part(i) {
                out.push_str(before);
                out.push_str(part);
            }
        }
        if let Some(zone) = part(7) {
            let zone = zone.replace('\'', "");
            match (zone.as_str(), zone.get(3..)) {
                ("Z", _) => out.push('Z'),
                (_, Some(minutes)) if !minutes.is_empty() => out.push_str(&format!("{}:{minutes}", &zone[..3])),
                _ => out.push_str(&format!("{zone}:00")),
            }
        }
        out
    } else {
        text
    };
    let is_valid = if pyext::re!(r"\A\d{4}\Z").is_match(&text) {
        text != "0000"
    } else if pyext::re!(r"\A\d{4}-\d{2}\Z").is_match(&text) {
        is_iso_date(&format!("{text}-01"))
    } else if text.contains('T') {
        is_iso_time(&text.replace('Z', "+00:00"))
    } else {
        is_iso_date(&text)
    };
    is_valid.then_some(text)
}

/// The size of a page in whole points, and how its pictures were turned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PageLayout {
    #[serde(rename = "page_idx")]
    pub index: usize,
    pub width_pt: i64,
    pub height_pt: i64,
    /// The number of a block and the angle at which it stands on the page.
    #[serde(skip_serializing_if = "Vec::is_empty", serialize_with = "as_map")]
    pub image_rotations: Vec<(usize, i32)>,
}

fn as_map<S: Serializer>(pairs: &[(usize, i32)], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(pairs.iter().map(|(index, angle)| (index.to_string(), angle)))
}

fn transforms_as_map<S: Serializer>(pairs: &&[Transform], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(pairs.iter().map(|(index, matrix)| (index.to_string(), matrix)))
}

/// The nearest whole number of points; `None` for less than one.
pub fn whole_points(length: f64) -> Option<i64> {
    let whole = length.floor();
    let whole = whole as i64 + i64::from(length - whole >= 0.5);
    (length.is_finite() && whole > 0).then_some(whole)
}

/// The page and the matrix, by rows, that takes shares of the straightened
/// page to shares of the page in the file.
pub type Transform = (usize, [[f64; 3]; 3]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Flash,
    Basic,
    Standard,
    Advanced,
    /// Not one of MinerU's: it does what PaddleOCR-VL 1.8 does.
    #[serde(rename = "paddleocr-vl")]
    PaddleOcrVl,
}

impl Tier {
    /// Those of MinerU, from the fastest to the most thorough.
    pub const ALL: [Self; 4] = [Self::Flash, Self::Basic, Self::Standard, Self::Advanced];

    pub fn name(self) -> &'static str {
        match self {
            Self::Flash => "flash",
            Self::Basic => "basic",
            Self::Standard => "standard",
            Self::Advanced => "advanced",
            Self::PaddleOcrVl => "paddleocr-vl",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.name() == name)
    }
}

/// Where the text of a document came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TextSource {
    Txt,
    Ocr,
}

/// The file with the pages that long ones were divided into, whose numbers the
/// document has.
#[derive(Clone, Debug)]
pub struct Divided {
    pub pdf: Content,
    /// Where its pages come from, as JSON.
    pub plan: String,
}

/// A document as it is after all steps.
#[derive(Clone, Debug)]
pub struct Document {
    pub suffix: &'static str,
    pub properties: Properties,
    pub tier: Tier,
    pub source: TextSource,
    /// `None` for formats without pages of a fixed size.
    pub layout: Option<Vec<PageLayout>>,
    /// For the pages that were straightened.
    pub transforms: Vec<Transform>,
    pub pages: Vec<Page>,
    /// Whether these are all pages of the file.
    pub is_full: bool,
    /// How a picture was made a page, if it is one page.
    pub image_plan: Option<serde_json::Value>,
    pub divided: Option<Divided>,
    /// What the tier `paddleocr-vl` writes, in place of Markdown from the blocks.
    pub markdown: Option<String>,
}

impl Document {
    /// Writes what is known about the file and how it was read.
    pub fn put_head<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
        #[derive(Serialize)]
        struct Producer {
            name: &'static str,
            version: &'static str,
        }
        #[derive(Serialize)]
        struct Metadata<'a> {
            file_suffix: &'a str,
            producer: Producer,
            document: &'a Properties,
        }
        #[derive(Serialize)]
        struct Mineru {
            tier: Tier,
            parse_mode: TextSource,
        }
        #[derive(Serialize)]
        struct Layout<'a> {
            version: u8,
            pages: &'a [PageLayout],
        }
        #[derive(Serialize)]
        struct Extensions<'a> {
            mineru: Mineru,
            #[serde(skip_serializing_if = "Option::is_none")]
            docvortex_layout: Option<Layout<'a>>,
            #[serde(skip_serializing_if = "<[_]>::is_empty", serialize_with = "transforms_as_map")]
            mineru_source_transforms: &'a [Transform],
            #[serde(skip_serializing_if = "Option::is_none")]
            mineru_single_page_image_plan: Option<&'a serde_json::Value>,
        }
        map.serialize_entry(
            "metadata",
            &Metadata {
                file_suffix: self.suffix,
                producer: Producer { name: "mineru", version: VERSION },
                document: &self.properties,
            },
        )?;
        let extensions = Extensions {
            mineru: Mineru { tier: self.tier, parse_mode: self.source },
            docvortex_layout: self.layout.as_deref().map(|pages| Layout { version: 1, pages }),
            mineru_source_transforms: &self.transforms,
            mineru_single_page_image_plan: self.image_plan.as_ref(),
        };
        map.serialize_entry("extensions", &extensions)
    }
}

impl Serialize for Document {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        self.put_head(&mut map)?;
        map.serialize_entry("pages", &self.pages)?;
        map.serialize_entry("is_full_document", &self.is_full)?;
        map.serialize_entry("schema", "docvortex.middle")?;
        map.serialize_entry("schema_version", "2.1")?;
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        let same = ["2015", "2015-02", "2016-02-29", "2015-05-06T07:08:09Z", "2015-05-06T07:08+02:00", "20150506"];
        for text in same {
            assert_eq!(date(text).as_deref(), Some(text));
        }
        assert_eq!(date("D:20150506070809+02'00'").unwrap(), "2015-05-06T07:08:09+02:00");
        assert_eq!(date("D:20150506070809-05").unwrap(), "2015-05-06T07:08:09-05:00");
        assert_eq!(date("D:20150506070809Z").unwrap(), "2015-05-06T07:08:09Z");
        assert_eq!(date("D:201505").unwrap(), "2015-05");
        for text in ["D:20150230", "2015-02-29", "Mon May 5", "2015-05-06T25:00", "D:2015Z", ""] {
            assert_eq!(date(text), None, "{text}");
        }
    }

    #[test]
    fn half_points_round_up() {
        assert_eq!([612.5, 612.49, 0.4].map(whole_points), [Some(613), Some(612), None]);
    }
}
