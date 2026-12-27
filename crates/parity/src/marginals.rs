use native::block::Block;
use native::geom;
use native::graphics::strong;
use native::marginals::{self, footnotes};
use native::model::{Id, Kind, Lines};
use native::page::Page;
use native::source::Source;
use native::tables::detect;
use serde_json::{Value, json};

type Change = (usize, usize, Option<&'static str>);

/// The roles of lines, to see what a step changes.
struct Kinds(Vec<Vec<Option<Kind>>>);

fn kinds<'a>(pages: impl Iterator<Item = (&'a Lines, &'a [Id])>) -> Vec<Vec<Option<Kind>>> {
    pages.map(|(lines, ids)| ids.iter().map(|id| lines[*id].kind).collect()).collect()
}

fn of_pages(pages: &[Page]) -> Vec<Vec<Option<Kind>>> {
    kinds(pages.iter().map(|p| (&p.lines, &p.ids[..])))
}

fn of_sources(sources: &[Source]) -> Vec<Vec<Option<Kind>>> {
    kinds(sources.iter().map(|s| (&s.lines, &s.ids[..])))
}

impl Kinds {
    fn changes(&mut self, now: Vec<Vec<Option<Kind>>>) -> Vec<Change> {
        let mut changes = Vec::new();
        for (i, (p, q)) in self.0.iter().zip(&now).enumerate() {
            for (j, (_, b)) in p.iter().zip(q).enumerate().filter(|(_, (a, b))| a != b) {
                changes.push((i, j, b.map(|k| k.name())));
            }
        }
        self.0 = now;
        changes
    }
}

fn prepared(source: &mut Source) -> Page {
    let strong = strong::boxes(source);
    let tables = detect::detect(source, &strong, &strong);
    let tables: Vec<_> = tables.iter().map(|t| t.core.unwrap_or(t.bbox)).collect();
    let is_inside = |id: &Id| {
        let b = &source.lines[*id].bbox;
        let (x, y) = (geom::center_x(b), geom::center_y(b));
        tables.iter().any(|t| (t[0]..=t[2]).contains(&x) && (t[1]..=t[3]).contains(&y))
    };
    let images = source.images.iter().chain(&strong);
    Page {
        size: source.size,
        ids: source.ids.iter().copied().filter(|id| !is_inside(id)).collect(),
        lines: source.lines.clone(),
        rules: source.rules.clone(),
        blocks: images.map(|b| Block::new(Kind::Image, *b, 0, String::new())).collect(),
        tables,
        ..Page::default()
    }
}

/// The steps that look at all pages.
pub const DOCUMENT: [fn(&mut [Page]); 9] = [
    marginals::classify_repeated_images,
    marginals::classify_repeated,
    marginals::classify_split_rows,
    marginals::classify_compound_header,
    marginals::classify_ruled_headers,
    marginals::classify_ruled_footers,
    marginals::classify_beyond_page_numbers,
    marginals::classify_below_footnotes,
    marginals::classify_first_footer,
];

fn classify(sources: &mut [Source], body: f64) -> Value {
    let mut pages: Vec<Page> = sources.iter_mut().map(prepared).collect();
    let mut kinds = Kinds(of_pages(&pages));
    pages.iter_mut().for_each(footnotes::classify_page);
    let page = kinds.changes(of_pages(&pages));
    let notes: Vec<_> = pages.iter().map(|p| p.footnotes.clone()).collect();
    let run = |step: &fn(&mut [Page])| {
        step(&mut pages);
        kinds.changes(of_pages(&pages))
    };
    let steps: Vec<_> = DOCUMENT.iter().map(run).collect();
    pages.iter_mut().for_each(|page| footnotes::classify_page_images(page, Some(body)));
    let deferred = kinds.changes(of_pages(&pages));
    let headers = |p: &Page| p.blocks.iter().filter(|b| b.kind == Kind::Header).map(|b| b.bbox).collect::<Vec<_>>();
    json!({
        "page": page, "footnotes": notes, "steps": steps, "deferred": deferred,
        "headers": pages.iter().map(headers).collect::<Vec<_>>(),
    })
}

pub fn lines(path: &str) -> Vec<Value> {
    let mut sources = match crate::tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let before = of_sources(&sources);
    let mut late = json!({"file": path, "way": "late"});
    let add = |line: &mut Value, more: Value| {
        if let (Value::Object(line), Value::Object(more)) = (line, more) {
            line.extend(more);
        }
    };
    add(&mut late, classify(&mut sources, 10.0));
    for (source, roles) in sources.iter_mut().zip(&before) {
        for (id, role) in source.ids.clone().into_iter().zip(roles) {
            source.lines[id].kind = *role;
        }
    }
    let mut kinds = Kinds(before);
    marginals::classify_sources(&mut sources);
    let raw = kinds.changes(of_sources(&sources));
    sources.iter_mut().take(1).for_each(footnotes::classify_correspondence);
    let mut early = json!({"file": path, "way": "early", "raw": raw, "contacts": kinds.changes(of_sources(&sources))});
    add(&mut early, classify(&mut sources, 12.0));
    vec![late, early]
}
