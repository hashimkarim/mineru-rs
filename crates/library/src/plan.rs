//! How long pages were divided: the port of `PaginationPlan` in
//! `parser/pagination.py`, which reads a plan that was kept.

use std::fs::File;
use std::io::Read;

use mineru::apart::{Held, pdf};
use pyext::re;
use serde_json::Value;

use crate::pages::Pages;

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// As it was written, but for the scope of old ones.
    pub json: String,
    pub source_sha256: String,
    pub source_count: i64,
    pub output_count: i64,
    /// The page of the file that each page is from.
    pub source_pages: Vec<i64>,
    /// Whether it is for the whole file.
    pub is_whole: bool,
    pub is_picture: bool,
}

type Result<T> = std::result::Result<T, String>;

fn number(value: Option<&Value>) -> Option<i64> {
    value.and_then(Value::as_i64)
}

impl Plan {
    pub fn read(text: &str) -> Result<Self> {
        let plan: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let plan = plan.as_object().ok_or("a plan is no object")?;
        let cuts = plan.get("cuts");
        let source = plan.get(if cuts.is_some() { "source_sha256" } else { "source_pdf_sha256" });
        let source = source.and_then(Value::as_str).filter(|digest| re!(r"\A[0-9a-f]{64}\Z").is_match(digest));
        let source_sha256 = source.ok_or("a plan does not say what it is for")?.to_string();
        let json = text.to_string();
        if let Some(cuts) = cuts {
            let form = (plan.get("schema_version").map_or(Some(1), Value::as_i64), plan.get("axis").map(Value::as_str));
            let length = match form {
                (Some(1), None | Some(Some("y"))) => plan.get("height_px"),
                (Some(2), Some(Some("x"))) => plan.get("width_px"),
                _ => return Err("a plan of another kind".into()),
            };
            let cuts: Option<Vec<i64>> = cuts.as_array().and_then(|all| all.iter().map(Value::as_i64).collect());
            let cuts = cuts.filter(|cuts| {
                cuts.len() > 1
                    && cuts[0] == 0
                    && cuts.last().copied() == number(length)
                    && cuts.windows(2).all(|two| two[0] < two[1])
            });
            let count = cuts.ok_or("wrong cuts in a plan")?.len() - 1;
            return Ok(Self {
                json,
                source_sha256,
                source_count: 1,
                output_count: count as i64,
                source_pages: vec![1; count],
                is_whole: true,
                is_picture: true,
            });
        }
        let count = |key: &str| number(plan.get(key)).filter(|count| *count > 0).ok_or("wrong page counts in a plan");
        let (source_count, output_count) = (count("source_page_count")?, count("output_page_count")?);
        let mappings = plan.get("page_mappings").and_then(Value::as_array).ok_or("a plan without pages")?;
        let page = |(index, item): (usize, &Value)| {
            let from = number(item.get("source_page_index")).filter(|page| (0..source_count).contains(page));
            from.filter(|_| number(item.get("output_page_index")) == Some(index as i64)).map(|page| page + 1)
        };
        let source_pages: Option<Vec<i64>> = mappings.iter().enumerate().map(page).collect();
        let source_pages = source_pages.filter(|pages| pages.len() as i64 == output_count && pages.is_sorted());
        let source_pages = source_pages.ok_or("wrong pages in a plan")?;
        let has_all = Pages::of(source_pages.iter().copied()).count() == source_count;
        let is_whole = match plan.get("scope").map(|scope| scope.as_str().unwrap_or_default()) {
            Some("document") if !has_all => return Err("a plan for a whole file lacks pages".into()),
            Some("document") => true,
            Some("selection") => false,
            None | Some("unknown") => has_all,
            Some(_) => return Err("a plan for something unknown".into()),
        };
        let mut json = json;
        if is_whole && plan.get("scope").and_then(Value::as_str) != Some("document") {
            let mut plan = plan.clone();
            plan.insert("scope".into(), "document".into());
            plan.sort_keys();
            json = Value::Object(plan).to_string();
        }
        Ok(Self { json, source_sha256, source_count, output_count, source_pages, is_whole, is_picture: false })
    }

    /// The pages that some pages of the file became.
    pub fn translate(&self, pages: &Pages) -> Pages {
        Pages::of((1..).zip(&self.source_pages).filter(|(_, source)| pages.has(**source)).map(|(page, _)| page))
    }

    /// Whether the divided file is the one of the plan.
    pub fn check_file(&self, file: Held) -> Result<()> {
        let mut start = [0; 5];
        let is_pdf = match file {
            Held::Bytes(data) => data.starts_with(b"%PDF-"),
            Held::File(path) => {
                File::open(path).and_then(|mut file| file.read_exact(&mut start)).is_ok() && start == *b"%PDF-"
            }
        };
        if !is_pdf {
            return Err("the divided file is no PDF".into());
        }
        let count = pdf::count(file).map_err(|e| e.message)?;
        let is_same = count as i64 == self.output_count;
        if is_same { Ok(()) } else { Err("the divided file has other pages than its plan says".into()) }
    }
}
