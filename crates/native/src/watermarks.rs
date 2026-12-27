//! Pages with a watermark: their drawings confuse the search for titles, so
//! lists, contents and parts of formulas are kept from becoming titles.

use pyext::re;

use crate::geom::{self, BBox};
use crate::model::{Id, Kind, Line, Lines};
use crate::source::Source;

const RELATIONS: &str = "=≈≃≅≠≤≥<>";
const OPERATORS: &str = "=≈≃≅≠≤≥<>+−–±×÷∓√∑∫";

fn keep_from_titles(line: &mut Line) {
    line.cannot_be_title = true;
    if line.is(Kind::ParagraphTitle) {
        line.kind = None;
        line.is_structural_title = false;
        line.is_section_title = false;
        line.title_band = None;
    }
}

fn words(text: &str) -> usize {
    re!(r"[A-Za-z]{2,}").count(text)
}

/// A line that begins with a number: the numbers, the line with them, the
/// line with the text, which may be the next one in the row, and the text.
struct Stem {
    prefix: Vec<String>,
    number: i64,
    line: Id,
    body: Id,
    text: String,
}

fn stems(lines: &Lines, ids: &[Id]) -> Vec<Stem> {
    let mut out = Vec::new();
    for id in ids {
        let line = &lines[*id];
        let full = re!(r"^\s*(\d+(?:\.\d+)*)\.?\s+([A-Za-z].+)\s*$").captures(&line.text);
        let (number, body, text) = if let Some(found) = full {
            let part = |i: usize| found.get(i).map_or(String::new(), |m| m.as_str().to_string());
            (part(1), *id, part(2))
        } else {
            let found = re!(r"^\s*(\d+(?:\.\d+)*)\.?\s*([A-Za-z].+)?\s*$\Z").captures(&line.text);
            let Some(found) = found.filter(|f| f.get(2).is_none() && pyext::strip(&line.text).ends_with('.')) else {
                continue;
            };
            let is_beside = |other: &&Id| {
                let l = &lines[**other];
                **other != *id
                    && line.row.is_some()
                    && l.row == line.row
                    && (0.0..=3.0 * line.height).contains(&(l.bbox[0] - line.bbox[2]))
                    && geom::overlap_y(&line.bbox, &l.bbox) >= 0.8
                    && words(&l.text) >= 4
            };
            let Some(body) = geom::first_min(ids.iter().filter(is_beside), |i| lines[**i].bbox[0]) else { continue };
            (found.get(1).map_or(String::new(), |m| m.as_str().to_string()), *body, lines[*body].text.clone())
        };
        let is_capital = text.chars().any(pyext::is_upper) && !text.chars().any(pyext::is_lower);
        if is_capital {
            continue;
        }
        let mut prefix: Vec<String> = number.split('.').map(String::from).collect();
        let Some(number) = prefix.pop().and_then(|n| pyext::parse_int(&n)) else { continue };
        out.push(Stem { prefix, number, line: *id, body, text });
    }
    out
}

/// Keeps numbered lists and the contents in a narrow panel from becoming
/// titles, and parts of formulas as well.
pub fn protect_lines(source: &mut Source) {
    let lines = &source.lines;
    let is_text = |id: &&Id| {
        let line = &lines[**id];
        line.is_upright() && line.height > 0.0 && !pyext::strip(&line.text).is_empty()
    };
    let ids: Vec<Id> = source.ids.iter().filter(is_text).copied().collect();
    if ids.is_empty() {
        return;
    }
    let em = geom::median(ids.iter().map(|id| lines[*id].height));
    let [width, height] = source.size;
    let filled = source.paths.iter().filter(|p| p.filled && p.form_depth == 0).flat_map(|p| &p.rectangles);
    let panels: Vec<&BBox> =
        filled.filter(|b| geom::width(b) <= 0.38 * width && geom::height(b) >= 0.2 * height).collect();
    let mut stems = stems(lines, &ids);
    stems.sort_by(|a, b| geom::by_top(&lines[a.line].bbox, &lines[b.line].bbox));
    let mut chains: Vec<Vec<Stem>> = Vec::new();
    for stem in stems {
        let continues = |chain: &&mut Vec<Stem>| {
            let last = &chain[chain.len() - 1];
            last.prefix == stem.prefix
                && last.number + 1 == stem.number
                && (lines[last.line].bbox[0] - lines[stem.line].bbox[0]).abs() <= 0.55 * em
                && (lines[last.body].height - lines[stem.body].height).abs() <= 0.2 * em
        };
        match chains.iter_mut().rev().find(continues) {
            Some(chain) => chain.push(stem),
            None => chains.push(vec![stem]),
        }
    }
    let mut kept: Vec<Id> = Vec::new();
    for chain in chains.iter().filter(|chain| chain.len() >= 3) {
        let bounds: Vec<&BBox> = chain.iter().map(|s| &lines[s.body].bbox).collect();
        let is_contents = chain.len() >= 5
            && panels.iter().any(|panel| bounds.iter().all(|b| geom::share_in(b, panel) >= 0.95))
            && bounds.windows(2).all(|w| (0.9 * em..=3.6 * em).contains(&(w[1][1] - w[0][1])));
        if !is_contents {
            let prose = chain.iter().filter(|s| words(&s.text) >= 6).count();
            if (prose as f64) < (chain.len() as f64 / 2.0).max(2.0) {
                continue;
            }
            let hangs = |stem: &&Stem| {
                let (line, body) = (&lines[stem.line], &lines[stem.body]);
                ids.iter().filter(|id| **id != stem.body).map(|id| &lines[*id]).any(|l| {
                    l.font == body.font
                        && (0.6 * em..=3.6 * em).contains(&(l.bbox[0] - line.bbox[0]))
                        && (-0.18 * em..=0.95 * em).contains(&(l.bbox[1] - body.bbox[3]))
                        && l.bbox[1] - body.bbox[1] >= 0.55 * em
                        && words(&l.text) >= 4
                })
            };
            if chain.iter().filter(hangs).count() < 2 {
                continue;
            }
        }
        kept.extend(chain.iter().flat_map(|s| [s.line, s.body]));
    }
    kept.into_iter().for_each(|id| keep_from_titles(&mut source.lines[id]));
    protect_formulas(&mut source.lines, &ids, &[], &ids);
}

/// Keeps parts of formulas from becoming titles. `all` are the lines among
/// which operators are looked for.
pub fn protect_formulas(lines: &mut Lines, ids: &[Id], equations: &[BBox], all: &[Id]) {
    let has = |text: &str, signs: &str| text.chars().any(|c| signs.contains(c));
    let is_anchor = |id: &&Id| lines[**id].is_upright() && has(&lines[**id].text, OPERATORS);
    let anchors: Vec<(Id, BBox)> = all.iter().filter(is_anchor).map(|id| (*id, lines[*id].bbox)).collect();
    for id in ids {
        let line = &mut lines[*id];
        let (text, em, b) = (pyext::strip(&line.text), line.height, line.bbox);
        let is_word = |word: &&str| {
            word.len() > 2
                && !["sin", "cos", "tan", "log", "exp", "lim", "max", "min"]
                    .contains(&word.to_ascii_lowercase().as_str())
        };
        if !line.is_upright()
            || em <= 0.0
            || !(line.kind.is_none() || line.is(Kind::ParagraphTitle))
            || text.is_empty()
            || pyext::len(text) > 36
            || re!(r"[A-Za-z]+").find_all(text).iter().any(is_word)
            || re!(r"[\u3400-\u9fff]").is_match(text)
        {
            continue;
        }
        let is_near = |(other, a): &(Id, BBox)| {
            other != id && (geom::center_y(&b) - geom::center_y(a)).abs() <= 1.45 * em && geom::gap_x(&b, a) <= 1.4 * em
        };
        if has(text, RELATIONS)
            || equations.iter().any(|region| geom::share_in(&b, region) >= 0.6)
            || anchors.iter().any(is_near)
        {
            keep_from_titles(line);
        }
    }
}
