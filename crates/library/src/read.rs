//! Reads what was made of a document: the port of
//! `services/content_read_svc.py`.

use std::fs;
use std::path::Path;

use blocks::block::{Block, Image, Kind};
use blocks::document::Tier;
use blocks::post::Page;
use render::markdown;
use serde::Serialize;

use crate::Library;
use crate::batches::{Found, Loaded};
use crate::fault::{Fault, Result};
use crate::kinds;
use crate::locator::{Locator, Place};
use crate::names::{ParseStatus, PictureFormat};
use crate::pages::Pages;
use crate::rows::{Batch, Doc};
use crate::snapshot::{self, Asset};

/// How much is given at once, in code points.
pub const LIMIT: i64 = 30_000;

/// So many pages are given if none are named.
const PAGES: i64 = 10;

/// What a text of a document is asked for by.
#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub tier: Tier,
    pub pages: Option<&'a str>,
    /// Where the text before ended.
    pub after: Option<&'a str>,
    pub limit: i64,
    pub format: &'a str,
    /// Leaves out the numbers of the pages.
    pub is_plain: bool,
}

/// What a place is asked for by.
#[derive(Clone, Copy)]
pub struct Looking<'a> {
    pub after: Option<&'a str>,
    /// So many pages or blocks around it are given too.
    pub context: i64,
    pub limit: i64,
    /// A picture of it instead of its text.
    pub picture: Option<PictureFormat>,
    pub is_plain: bool,
}

#[derive(Debug, Serialize)]
pub struct Scope {
    page_range: Option<String>,
    after: Option<String>,
    limit: i64,
    locator: Option<String>,
    context: i64,
    image_format: Option<PictureFormat>,
}

/// A part of what is given.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Part {
    page_range: String,
    start: String,
    end: String,
}

/// How to ask for what comes next.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Next {
    page_range: Option<String>,
    after: Option<String>,
    locator: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Reply {
    pub sha256: String,
    pub short_id: String,
    pub tier: Tier,
    pub format: &'static str,
    pub content: String,
    pub request_scope: Scope,
    pub content_ranges: Vec<Part>,
    pub truncated: bool,
    pub next_request: Option<Next>,
    pub asset: Option<Asset>,
}

#[derive(Debug, Serialize)]
pub struct Export {
    sha256: String,
    short_id: String,
    tier: Tier,
    output: String,
}

/// Which way the next request is written.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Pages,
    Place,
    /// The same set of pages, from another place on.
    Set,
}

/// A request that was checked.
struct Plan {
    doc: Doc,
    tier: Tier,
    pages: Option<Pages>,
    after: Option<String>,
    locator: Option<String>,
    /// What the locator points at, if that is on one page.
    target: Option<Place>,
    context: i64,
    limit: i64,
    is_plain: bool,
    way: Way,
}

fn invalid(message: &str, param: &str) -> Fault {
    Fault::invalid(message).at(param)
}

fn is_paginated(doc: &Doc) -> bool {
    doc.page_count.is_some_and(|count| count > 1)
}

/// The pages that are given for a request, or `None` for all that are there.
fn window(pages: Option<&str>, after: Option<&Place>, doc: &Doc) -> Result<Option<Pages>> {
    let pages = pages.filter(|pages| !pyext::strip(pages).is_empty());
    let count = doc.page_count.filter(|count| *count != 0).unwrap_or(1);
    if !is_paginated(doc) && pages.is_none_or(|pages| pyext::strip(pages) == "all") {
        return Ok(None);
    }
    Ok(Some(match (pages, after) {
        (Some(pages), _) => Pages::resolve(pages, count)?,
        (None, after) => {
            let first = after.map_or(1, |place| place.page);
            Pages::range(first, count.min(first.saturating_add(PAGES - 1)))
        }
    }))
}

fn check_after(after: &Place, doc: &Doc, tier: Tier, pages: Option<&Pages>) -> Result<()> {
    if after.document != doc.short_id {
        return Err(invalid("after cursor does not belong to this document.", "after"));
    }
    if after.tier != tier {
        return Err(invalid("after cursor tier does not match request tier.", "after"));
    }
    if pages.is_some_and(|pages| !pages.is_empty() && !pages.has(after.page)) {
        return Err(invalid("after cursor is outside requested page_range.", "after"));
    }
    Ok(())
}

/// The block with a number, from 1.
pub(crate) fn block_of(page: &Page, number: i64) -> Option<&Block> {
    page.blocks.iter().find(|block| block.index.is_some_and(|index| index as i64 + 1 == number))
}

/// The pictures in a block, its own first.
fn images(block: &Block) -> Vec<&Image> {
    std::iter::once(&block.image).chain(block.children().iter().flat_map(images)).collect()
}

/// How a picture of a block can be had.
pub(crate) enum Origin<'a> {
    /// From its place on the page.
    Page,
    Inline(&'a blocks::block::Picture),
}

pub(crate) fn origin(block: &Block) -> Option<Origin<'_>> {
    if snapshot::place_of(block).is_some() {
        return Some(Origin::Page);
    }
    images(block).into_iter().find_map(|image| image.inline.as_ref()).map(Origin::Inline)
}

fn mark(page: i64, count: Option<i64>) -> String {
    count.map_or_else(|| format!("<!-- page {page} -->"), |count| format!("<!-- page {page} of {count} -->"))
}

/// The end of a text of at most `limit` code points, if possible after a
/// paragraph, a line, a sentence or a word.
fn cut(text: &str, limit: usize) -> usize {
    let length = pyext::len(text);
    if length <= limit {
        return length;
    }
    let window = pyext::slice(text, 0, limit);
    let ends = ["\n\n", "\n", "。", ". ", " "].iter().filter_map(|end| {
        let at = pyext::len(&window[..window.rfind(end)?]);
        (at > limit / 2).then(|| at + pyext::len(end))
    });
    ends.into_iter().next().unwrap_or(limit)
}

/// The text of a document as far as it fits.
#[derive(Default)]
struct Text {
    content: String,
    parts: Vec<Part>,
    is_cut: bool,
    last_page: i64,
    next_page: Option<i64>,
    /// It ends inside of `last_page`.
    is_cut_in_page: bool,
}

/// Parts of a text with empty lines between them.
#[derive(Default)]
struct Joined {
    text: String,
    length: usize,
}

impl Joined {
    fn length_with(&self, other: usize) -> usize {
        match (self.length, other) {
            (0, other) => other,
            (length, 0) => length,
            (length, other) => length + 2 + other,
        }
    }

    fn add(&mut self, text: &str) {
        self.length = self.length_with(pyext::len(text));
        if !self.text.is_empty() && !text.is_empty() {
            self.text += "\n\n";
        }
        self.text += text;
    }
}

/// Joins parts whose pages follow each other.
fn merged(parts: Vec<(Pages, String, String)>) -> Vec<Part> {
    let mut out: Vec<(Pages, String, String)> = Vec::new();
    for (pages, start, end) in parts {
        match out.last_mut() {
            Some(last) if last.0.last().zip(pages.first()).is_some_and(|(a, b)| a + 1 == b) => {
                last.0 = last.0.with(&pages);
                last.2 = end;
            }
            _ => out.push((pages, start, end)),
        }
    }
    out.into_iter().map(|(pages, start, end)| Part { page_range: pages.to_string(), start, end }).collect()
}

/// What is written of the pages of a request.
struct Writer<'a> {
    plan: &'a Plan,
    after: Option<Place>,
    /// Pages and their blocks, which are numbered from 1.
    pages: &'a [(i64, Vec<(i64, String)>)],
}

impl Writer<'_> {
    fn write(&self) -> Text {
        let plan = self.plan;
        let limit = plan.limit as usize;
        let after = self.after.as_ref();
        let mut out = Joined::default();
        let mut parts = Vec::new();
        let mut text = Text::default();
        let mut has_started = after.is_none();
        let finish = |mut text: Text, out: Joined, parts| {
            (text.content, text.parts) = (out.text, merged(parts));
            text
        };
        for (number, blocks) in self.pages {
            let number = *number;
            if after.is_some_and(|after| number < after.page) {
                continue;
            }
            let after_here = after.filter(|after| after.page == number);
            let around = plan.target.as_ref().filter(|target| target.page == number).and_then(|target| target.block);
            let around = around.map(|block| (block - plan.context).max(1)..=block.saturating_add(plan.context));
            let place = Place::page(&plan.doc.short_id, plan.tier, number);
            let (mut start, mut end) = (place.clone(), place.clone());
            let mut page = Joined::default();
            let mut is_first = true;
            for (block, content) in blocks {
                if around.as_ref().is_some_and(|around| !around.contains(block)) {
                    continue;
                }
                let mut offset = 0;
                if let Some(after) = after_here {
                    match (after.block, after.offset) {
                        (None, _) => continue,
                        (Some(last), _) if *block < last => continue,
                        (Some(last), None) if *block == last => continue,
                        (Some(last), Some(at)) if *block == last => offset = at as usize,
                        _ => {}
                    }
                }
                has_started = true;
                let content = pyext::slice(content, offset, usize::MAX);
                if content.is_empty() {
                    continue;
                }
                let place = place.block(*block);
                if is_first && after.is_some_and(|after| after.block.is_some()) {
                    start = if offset > 0 { place.at(offset) } else { place.clone() };
                }
                is_first = false;
                let length = page.length_with(pyext::len(content));
                if out.length_with(length) <= limit {
                    page.add(content);
                    end = place;
                    continue;
                }
                if !out.text.is_empty() {
                    (text.is_cut, text.next_page) = (true, Some(number));
                    return finish(text, out, parts);
                }
                text.is_cut_in_page = true;
                if page.text.is_empty() {
                    let length = cut(content, limit);
                    page.add(pyext::slice(content, 0, length));
                    end = place.at(offset + length);
                }
                break;
            }
            let has_text = !page.text.is_empty();
            if !has_text {
                if after_here.is_some() || around.is_some() || plan.target.as_ref().is_some_and(|t| t.block.is_some()) {
                    continue;
                }
                has_started = true;
            }
            if !has_started {
                continue;
            }
            if !plan.is_plain {
                out.add(&mark(number, plan.doc.page_count));
            }
            if has_text {
                out.add(&page.text);
            }
            text.last_page = number;
            parts.push((Pages::range(number, number), start.to_string(), end.to_string()));
            if text.is_cut_in_page {
                (text.is_cut, text.next_page) = (true, Some(number));
                return finish(text, out, parts);
            }
            if out.length >= limit {
                text.next_page = Some(number + 1);
                text.is_cut = self.pages.last().is_some_and(|(last, _)| number < *last);
                return finish(text, out, parts);
            }
        }
        finish(text, out, parts)
    }
}

impl Text {
    fn end(&self) -> Option<String> {
        self.parts.last().map(|part| part.end.clone())
    }

    fn next(&self, plan: &Plan) -> Option<Next> {
        self.parts.last()?;
        let count = plan.doc.page_count.filter(|count| *count != 0).unwrap_or(self.last_page);
        match plan.way {
            Way::Set => {
                let locator = plan.locator.clone().filter(|_| self.is_cut)?;
                Some(Next { locator: Some(locator), after: self.end(), ..Next::default() })
            }
            Way::Place => self.next_place(plan, count),
            Way::Pages => self.next_pages(plan, count),
        }
    }

    fn next_place(&self, plan: &Plan, count: i64) -> Option<Next> {
        let next = |locator: String| Some(Next { locator: Some(locator), ..Next::default() });
        if self.is_cut {
            if plan.target.as_ref().is_some_and(|target| target.block.is_some()) {
                return next(self.end()?);
            }
            if self.is_cut_in_page {
                let locator = format!("doc:{}/tier:{}", plan.doc.short_id, plan.tier.name());
                return Some(Next { after: self.end(), locator: Some(locator), ..Next::default() });
            }
        }
        let page = self.next_page.filter(|_| self.is_cut).unwrap_or(self.last_page + 1);
        if !self.is_cut && page > count {
            return None;
        }
        next(Place::page(&plan.doc.short_id, plan.tier, page).to_string())
    }

    fn next_pages(&self, plan: &Plan, count: i64) -> Option<Next> {
        let is_paginated =
            is_paginated(&plan.doc) && (plan.pages.is_some() || plan.doc.file_type.as_deref() == Some("pdf"));
        if !is_paginated {
            return self.is_cut.then(|| Next { after: self.end(), ..Next::default() });
        }
        let last = plan.pages.as_ref().and_then(Pages::last);
        let next =
            |first: i64, last: i64| Next { page_range: Some(Pages::range(first, last).to_string()), ..Next::default() };
        if self.is_cut {
            let first = self.next_page.unwrap_or(self.last_page);
            if self.is_cut_in_page {
                return Some(Next { after: self.end(), ..next(first, last.unwrap_or(first)) });
            }
            let last = last.unwrap_or(count.min(first + PAGES - 1));
            if first <= last {
                return Some(next(first, last));
            }
            let pages = plan.pages.as_ref().map(ToString::to_string);
            return plan.after.is_some().then(|| Next { page_range: pages, after: self.end(), locator: None });
        }
        let first = self.last_page + 1;
        (first <= count).then(|| next(first, count.min(first + PAGES - 1)))
    }
}

impl Library {
    /// The text of some pages of a document.
    pub fn read_document(&self, name: &str, reading: Reading) -> Result<Reply> {
        if reading.format != "markdown" {
            return Err(invalid("Only markdown is currently implemented for parse content.", "format"));
        }
        let doc = self.store.doc(name, "doc_ref")?;
        let has_pages = doc.file_type.as_deref() == Some("pdf");
        let is_asked = crate::pages::normalized(reading.pages)?.is_some();
        let after = Place::read(reading.after);
        let pages = match has_pages || is_asked {
            // Only a window that starts there needs the place.
            true if !is_asked && is_paginated(&doc) => window(reading.pages, after.clone()?.as_ref(), &doc)?,
            true => window(reading.pages, None, &doc)?,
            false => None,
        };
        if let Some(after) = after? {
            check_after(&after, &doc, reading.tier, pages.as_ref())?;
        }
        self.give_text(&Plan {
            doc,
            tier: reading.tier,
            pages,
            after: reading.after.map(Into::into),
            locator: None,
            target: None,
            context: 0,
            limit: reading.limit.max(1),
            is_plain: reading.is_plain,
            way: Way::Pages,
        })
    }

    /// The best tier but `flash` that a document can be read in.
    fn best_tier(&self, sha256: &str) -> Result<Option<Tier>> {
        let sql = "SELECT * FROM parses WHERE sha256=? AND status=? ORDER BY done_at DESC";
        let batches = self.store.rows(sql, rusqlite::params![sha256, ParseStatus::Done], Batch::read)?;
        let has = |tier: &&Tier| batches.iter().any(|b| b.tier == **tier && self.batches.is_readable(b));
        Ok(Tier::ALL.iter().rev().filter(|tier| **tier != Tier::Flash).find(has).copied())
    }

    /// What is at a place of a document, as text or as a picture.
    pub fn read_place(&self, locator: &str, looking: Looking) -> Result<Reply> {
        let context = looking.context.max(0);
        let asked = Locator::read(locator)?;
        let name = &asked.document;
        let doc = self.store.row("SELECT * FROM docs WHERE short_id=?", [name], Doc::read)?;
        let doc =
            doc.ok_or_else(|| Fault::new("doc_not_found", format!("Document {name} not found.")).at("locator"))?;
        if kinds::is_text_kind(doc.file_type.as_deref()) {
            let message = "Text files do not require MinerU parsing. Read the file directly.";
            return Err(Fault::new("parse_not_required", message).at("locator"));
        }
        let named = asked.pages(doc.page_count)?;
        let tier = match asked.tier {
            Some(tier) => tier,
            None => self.best_tier(&doc.sha256)?.ok_or_else(|| {
                let message =
                    format!("No current parsed tier is cached for document {name}; reparse the source document.");
                Fault::new("tier_not_cached", message).at("locator")
            })?,
        };
        let no_context = |message: &str| Err(Fault::new("context_not_applicable", message).at("context"));
        if looking.picture.is_some() && context > 0 {
            return no_context("context is not supported for image reads.");
        }
        if named.as_ref().is_some_and(|pages| pages.count() > 1) {
            if asked.block.is_some() {
                let message = "Block and char locators require a single page.";
                return Err(Fault::new("invalid_locator", message).at("locator"));
            }
            if looking.picture.is_some() {
                let message = "image format supports only one page.";
                return Err(Fault::new("multi_page_image_not_supported", message).at("locator"));
            }
            if context > 0 {
                return no_context("context requires a single page.");
            }
        }
        let page = named.as_ref().filter(|pages| pages.count() == 1).and_then(Pages::first);
        if page.is_none() && context > 0 {
            return no_context("context requires a page, block, or char locator.");
        }
        let mut pages = match (&named, page) {
            (Some(pages), _) if context == 0 => Some(pages.clone()),
            (_, Some(page)) => {
                let count = doc.page_count.filter(|count| *count != 0).unwrap_or(1);
                Some(Pages::range((page - context).max(1), count.min(page.saturating_add(context))))
            }
            _ => window(None, None, &doc)?,
        };
        if let Some(after) = looking.after {
            if asked.block.is_some() || context > 0 || looking.picture.is_some() {
                let message = "after requires a Markdown document or page selection without context.";
                return Err(invalid(message, "after"));
            }
            let after = Place::read(Some(after))?.ok_or_else(|| {
                Fault::new("invalid_locator", "after must be a non-empty content cursor.").at("after")
            })?;
            if named.is_some() {
                check_after(&after, &doc, tier, pages.as_ref())?;
            } else {
                check_after(&after, &doc, tier, None)?;
                let page = after.page + i64::from(after.block.is_none());
                pages = Some(Pages::range(page, page));
            }
        }
        let mut target = page.map(|page| Place::page(&doc.short_id, tier, page));
        if let Some(target) = &mut target {
            (target.block, target.offset) = (asked.block, asked.offset);
        }
        let written = match (&named, &target) {
            (Some(pages), _) if asked.is_set && asked.block.is_none() => {
                format!("doc:{}/tier:{}/page:{pages}", doc.short_id, tier.name())
            }
            (_, Some(target)) => target.to_string(),
            _ => format!("doc:{}/tier:{}", doc.short_id, tier.name()),
        };
        let from = target.as_ref().filter(|target| target.offset.is_some()).map(ToString::to_string);
        let is_set = asked.is_set && asked.block.is_none() && context == 0;
        let is_set = is_set || looking.after.is_some() && named.is_some();
        let plan = Plan {
            doc,
            tier,
            pages,
            after: looking.after.map(Into::into).or(from),
            locator: Some(written),
            target,
            context,
            limit: looking.limit.max(1),
            is_plain: looking.is_plain,
            way: if is_set { Way::Set } else { Way::Place },
        };
        match looking.picture {
            Some(format) => self.give_picture(&plan, format),
            None => self.give_text(&plan),
        }
    }

    /// The pages of a request that are there, with the batches they are from.
    fn load(&self, sha256: &str, tier: Tier, pages: Option<&Pages>) -> Result<(Vec<Batch>, Loaded)> {
        let pages = pages.filter(|pages| !pages.is_empty());
        let batches = self.store.done(sha256, tier)?;
        let mut loaded = self.batches.load(&batches, pages)?;
        if let Some(pages) = pages {
            loaded.pages.retain(|index, _| pages.has(*index as i64 + 1));
        }
        if loaded.pages.is_empty() {
            return Err(Fault::new("not_cached", "Requested parsed content is not cached.").at("page_range"));
        }
        Ok((batches, loaded))
    }

    /// The text of the blocks of a page, with places instead of pictures.
    fn texts(&self, doc: &Doc, tier: Tier, page: &Page) -> Vec<(i64, String)> {
        let place = Place::page(&doc.short_id, tier, page.index as i64 + 1);
        let number = |block: &Block| block.index.map_or(0, |index| index as i64 + 1);
        let picture = |block: &Block| {
            let label = match block.kind {
                Kind::Table => "Table block",
                Kind::Chart => "Chart block",
                Kind::Equation => "Formula block",
                _ => "Image block",
            };
            if origin(block).is_some() {
                return markdown::picture(&place.block(number(block)).to_string(), label);
            }
            let url = images(block).into_iter().find_map(|image| image.url.as_deref().filter(|url| !url.is_empty()));
            url.map_or_else(|| format!("![{label}]()"), |url| markdown::picture(url, label))
        };
        let options =
            markdown::Options { delimiters: self.delimiters.clone(), picture: Some(&picture), ..Default::default() };
        let text = |block: &Block| (number(block), pyext::strip(&markdown::single(block, &options)).to_string());
        page.blocks.iter().map(text).filter(|(_, text)| !text.is_empty()).collect()
    }

    fn reply(&self, plan: &Plan, format: Option<PictureFormat>) -> Reply {
        Reply {
            sha256: plan.doc.sha256.clone(),
            short_id: plan.doc.short_id.clone(),
            tier: plan.tier,
            format: if format.is_some() { "image" } else { "markdown" },
            content: String::new(),
            request_scope: Scope {
                page_range: plan.pages.as_ref().map(ToString::to_string),
                after: plan.after.clone(),
                limit: plan.limit,
                locator: plan.locator.clone(),
                context: plan.context,
                image_format: format,
            },
            content_ranges: Vec::new(),
            truncated: false,
            next_request: None,
            asset: None,
        }
    }

    fn give_text(&self, plan: &Plan) -> Result<Reply> {
        let (_, loaded) = self.load(&plan.doc.sha256, plan.tier, plan.pages.as_ref())?;
        let near = |page: i64| match &plan.target {
            Some(target) if plan.context > 0 => (page - target.page).abs() <= plan.context,
            _ => true,
        };
        let pages = loaded.pages.values().map(|found| &found.page).filter(|page| near(page.index as i64 + 1));
        let pages: Vec<_> = pages.map(|page| (page.index as i64 + 1, self.texts(&plan.doc, plan.tier, page))).collect();
        let text = Writer { plan, after: Place::read(plan.after.as_deref())?, pages: &pages }.write();
        if text.parts.is_empty() {
            let message = "Requested parsed content is not cached after cursor.";
            return Err(Fault::new("not_cached", message).at("after"));
        }
        let next_request = text.next(plan);
        Ok(Reply {
            next_request,
            content: text.content,
            content_ranges: text.parts,
            truncated: text.is_cut,
            ..self.reply(plan, None)
        })
    }

    fn give_picture(&self, plan: &Plan, format: PictureFormat) -> Result<Reply> {
        let (batches, mut loaded) = self.load(&plan.doc.sha256, plan.tier, plan.pages.as_ref())?;
        let Some(target) = &plan.target else {
            let message = "image format requires a page or block locator.";
            return Err(Fault::new("format_not_supported", message).at("format"));
        };
        let Some(found) = usize::try_from(target.page - 1).ok().and_then(|index| loaded.pages.remove(&index)) else {
            let message = format!("Page {} is not cached.", target.page);
            return Err(Fault::new("page_not_cached", message).at("locator"));
        };
        let document = loaded.documents[found.batch].take();
        let page = snapshot::on_file(found.page, document.as_ref().map_or(&[], |document| &document.transforms));
        let source =
            snapshot::Source { batch: &batches[found.batch], plan: document.and_then(|document| document.image_plan) };
        let block = target.block.map(|number| {
            let message = format!("Block {number} not found.");
            block_of(&page, number).ok_or_else(|| Fault::new("block_not_found", message).at("locator"))
        });
        let picture = match block.transpose()? {
            None => self.draw(&source, target.page, None, format)?,
            Some(block) => match origin(block) {
                None => {
                    let message = "Block image asset is not available.";
                    return Err(Fault::new("asset_not_available", message).at("locator"));
                }
                Some(Origin::Page) => self.draw(&source, target.page, snapshot::place_of(block), format)?,
                Some(Origin::Inline(picture)) => snapshot::encoded_again(&picture.data, format)?,
            },
        };
        let asset = picture.write(&self.batches.0, &plan.doc.short_id).map_err(Fault::internal)?;
        let place = plan.locator.clone().unwrap_or_else(|| target.to_string());
        let part = Part { page_range: target.page.to_string(), start: place.clone(), end: place };
        Ok(Reply { content_ranges: vec![part], asset: Some(asset), ..self.reply(plan, Some(format)) })
    }

    /// Writes the text of all pages, or of some, into a file.
    pub fn export(&self, name: &str, tier: Tier, pages: Option<&str>, to: &str, is_plain: bool) -> Result<Export> {
        let doc = self.store.doc(name, "doc_ref")?;
        let pages = crate::pages::normalized(pages)?;
        let pages = match (pages, doc.page_count) {
            (Some(pages), Some(count)) => Some(Pages::resolve(&pages, count)?),
            (Some(pages), None) if pages != "all" => Some(Pages::read(&pages)?),
            _ => None,
        };
        let (_, loaded) = self.load(&doc.sha256, tier, pages.as_ref())?;
        let mut out = Joined::default();
        for Found { page, .. } in loaded.pages.values() {
            if !is_plain {
                out.add(&mark(page.index as i64 + 1, doc.page_count));
            }
            for (_, text) in self.texts(&doc, tier, page) {
                out.add(&text);
            }
        }
        let output = crate::place::normal(to);
        if let Some(folder) = Path::new(&output).parent() {
            fs::create_dir_all(folder).map_err(Fault::internal)?;
        }
        fs::write(&output, out.text).map_err(Fault::internal)?;
        Ok(Export { sha256: doc.sha256, short_id: doc.short_id, tier, output })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_end_softly() {
        assert_eq!(cut("one two three", 9), 8);
        assert_eq!(cut("one two\nthree", 12), 8);
        assert_eq!(cut("一二三。四五六", 5), 4);
        assert_eq!(cut("abcdefgh", 4), 4);
        assert_eq!(cut("abc", 4), 3);
    }
}
