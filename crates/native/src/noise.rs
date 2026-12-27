//! Numbers printed in light grey among black text, such as the line numbers
//! of a draft: the port of `text_noise.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use docvortex_core::rule_text;
use pyext::re;

use crate::geom::BBox;
use crate::model::Line;
use crate::source::Source;

type Rgba = [u32; 4];

/// The numbers that may be noise, each with the lines to compare it with.
fn candidates<'a>(lines: &[&'a Line], drawings: &[BBox]) -> Vec<(&'a Line, Vec<&'a Line>)> {
    let is_number = |line: &Line| re!(r"^\d{1,3}\Z").is_match(pyext::strip(&line.text));
    let may_be_noise = |line: &Line| line.angle == 0 && line.kind.is_none() && line.font.is_some() && line.height > 0.0;
    if !lines.iter().any(|line| may_be_noise(line) && is_number(line)) {
        return Vec::new();
    }
    let mut fonts = HashMap::new();
    let mut record = |line: &&Line| {
        let next = fonts.len();
        let english = re!(r"[A-Za-z]{2,}").count(&line.text);
        let chinese = re!(r"[\u3400-\u9fff]").count(&line.text);
        (
            line.bbox,
            line.height,
            line.angle == 0,
            line.font.is_some(),
            *fonts.entry(line.font.clone()).or_insert(next),
            is_number(line),
            english + chinese >= 5,
            english >= 5 || chinese >= 12,
            re!(r"^\s*\d{1,2}[.)、]\s*[A-Za-z\u3400-\u9fff]").is_match(&line.text),
            may_be_noise(line) && is_number(line),
        )
    };
    let records: Vec<_> = lines.iter().map(&mut record).collect();
    let found = rule_text::numeric_noise_candidates(&records, drawings);
    found.into_iter().map(|(at, prose)| (lines[at], prose.into_iter().map(|i| lines[i]).collect())).collect()
}

fn visible(line: &Line) -> impl Iterator<Item = usize> {
    line.chars.iter().filter(|c| c.has_text()).map(|c| c.index)
}

/// Takes such numbers off the page. `read_paint` gives the fill colours of
/// characters by their places in the text page.
pub fn exclude(source: &mut Source, drawings: &[BBox], read_paint: impl FnOnce(&[usize]) -> BTreeMap<usize, Rgba>) {
    let mut excluded = BTreeSet::new();
    {
        let lines = source.lines();
        let candidates = candidates(&lines, drawings);
        if candidates.is_empty() {
            return;
        }
        let wanted: BTreeSet<usize> = candidates
            .iter()
            .flat_map(|(line, prose)| visible(line).chain(prose.iter().flat_map(|l| visible(l))))
            .collect();
        let paint = read_paint(&wanted.into_iter().collect::<Vec<_>>());
        let is_faint = |index: usize| {
            paint.get(&index).is_some_and(|&[r, g, b, alpha]| {
                let (low, high) = (r.min(g).min(b), r.max(g).max(b));
                alpha != 0 && low >= 170 && high <= 225 && high - low <= 35
            })
        };
        for (line, prose) in candidates {
            if visible(line).next().is_none() || !visible(line).all(is_faint) {
                continue;
            }
            let others: Vec<&Rgba> =
                prose.iter().flat_map(|l| visible(l)).filter_map(|i| paint.get(&i)).filter(|c| c[3] > 0).collect();
            let is_dark =
                |c: &&&Rgba| 0.2126 * f64::from(c[0]) + 0.7152 * f64::from(c[1]) + 0.0722 * f64::from(c[2]) <= 120.0;
            let is_white = |c: &&&Rgba| c[0].min(c[1]).min(c[2]) >= 245;
            let most = 0.8 * others.len() as f64;
            if !others.is_empty()
                && (others.iter().filter(is_dark).count() as f64 >= most
                    || others.iter().filter(is_white).count() as f64 >= most)
            {
                excluded.insert(line.source);
            }
        }
    }
    if excluded.is_empty() {
        return;
    }
    let gone = source.lines().into_iter().filter(|l| excluded.contains(&l.source));
    let chars: BTreeSet<usize> = gone.flat_map(|l| l.chars.iter().map(|c| c.index)).collect();
    source.ids.retain(|id| !excluded.contains(&source.lines[*id].source));
    source.chars.retain(|c| !chars.contains(&c.index));
}
