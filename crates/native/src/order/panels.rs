//! Groups of blocks that are read one after another although they stand side
//! by side: the port of `panel_order.py`.

use std::collections::BTreeSet;

use pyext::re;

use super::hull;
use crate::block::Block;
use crate::geom::{self, BBox};
use crate::model::Kind;

type Groups = Vec<Vec<usize>>;

/// Joins the figures of each row if captions above them number them through.
pub fn join_numbered(blocks: &[Block], regions: Groups, body: &[usize]) -> Groups {
    struct Panel {
        region: usize,
        bbox: BBox,
        number: i64,
    }
    let panel = |(region, members): (usize, &Vec<usize>)| {
        let of = |kind: Kind| {
            let own: Vec<usize> = members.iter().copied().filter(|i| blocks[*i].kind == kind).collect();
            <[usize; 1]>::try_from(own).ok().map(|[i]| &blocks[i])
        };
        let (caption, image) = (of(Kind::Caption)?, of(Kind::Image)?);
        let found = re!(r"(?i)^\s*(?:图|Figure\s*|Fig\.?\s*)(\d+)(?:\s|[:：.])").captures(&caption.content)?;
        let number = pyext::parse_int(found.get(1)?.as_str())?;
        (caption.bbox[1] <= image.bbox[1]).then_some(Panel { region, bbox: caption.bbox, number })
    };
    let mut panels: Vec<Panel> = regions.iter().enumerate().filter_map(panel).collect();
    let em = geom::median(panels.iter().map(|panel| geom::height(&panel.bbox)));
    if panels.len() < 4 || em <= 0.0 {
        return regions;
    }
    let selected: Vec<usize> = panels.iter().map(|panel| panel.region).collect();
    panels.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    let mut rows: Vec<Vec<Panel>> = Vec::new();
    for panel in panels {
        match rows.last_mut().filter(|row| (panel.bbox[1] - row[0].bbox[1]).abs() <= 0.75 * em) {
            Some(row) => row.push(panel),
            None => rows.push(vec![panel]),
        }
    }
    let count = rows[0].len();
    if rows.len() < 2 || !(2..=3).contains(&count) || rows.iter().any(|row| row.len() != count) {
        return regions;
    }
    rows.iter_mut().for_each(|row| row.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0])));
    let is_aligned =
        |row: &Vec<Panel>| row.iter().zip(&rows[0]).all(|(a, b)| (a.bbox[0] - b.bbox[0]).abs() <= 0.75 * em);
    let numbers: Vec<i64> = rows.iter().flatten().map(|panel| panel.number).collect();
    if numbers.windows(2).any(|w| w[1] != w[0] + 1) || !rows.iter().all(is_aligned) {
        return regions;
    }
    let members: BTreeSet<usize> = selected.iter().flat_map(|region| regions[*region].iter().copied()).collect();
    let whole = hull(blocks, &members.iter().copied().collect::<Vec<_>>());
    let is_between = |i: &usize| {
        let block = &blocks[*i];
        !members.contains(i)
            && matches!(
                block.kind,
                Kind::Text | Kind::ParagraphTitle | Kind::DocTitle | Kind::Table | Kind::Equation | Kind::Code
            )
            && geom::overlap_x(&block.bbox, &whole) >= 0.1
            && geom::overlap_y(&block.bbox, &whole) >= 0.1
    };
    if body.iter().any(is_between) {
        return regions;
    }
    let joined = rows.iter().map(|row| row.iter().flat_map(|panel| regions[panel.region].iter().copied()).collect());
    let others = regions.iter().enumerate().filter(|(i, _)| !selected.contains(i)).map(|(_, region)| region.clone());
    others.chain(joined).collect()
}

/// Columns that each begin with a heading, side by side.
pub fn with_headings(blocks: &[Block], body: &[usize], used: &BTreeSet<usize>) -> Groups {
    let bbox = |i: usize| &blocks[i].bbox;
    let free = || body.iter().copied().filter(|i| !used.contains(i) && blocks[*i].angle == 0);
    let mut titles: Vec<usize> = free().filter(|i| blocks[*i].kind == Kind::ParagraphTitle).collect();
    titles.sort_by(|i, j| geom::order(bbox(*i)[1], bbox(*j)[1]));
    let mut bands: Groups = Vec::new();
    for i in titles {
        let b = bbox(i);
        match bands.last_mut().filter(|band| (b[1] - bbox(band[0])[1]).abs() <= 0.5 * geom::height(b)) {
            Some(band) => band.push(i),
            None => bands.push(vec![i]),
        }
    }
    let mut found = Vec::new();
    for mut band in bands.into_iter().filter(|band| band.len() >= 3) {
        band.sort_by(|i, j| geom::order(bbox(*i)[0], bbox(*j)[0]));
        let em = geom::median(band.iter().map(|i| geom::height(bbox(*i))));
        let fonts = &blocks[band[0]].fonts;
        if em <= 0.0
            || band.iter().any(|i| !(0.9 * em..=1.1 * em).contains(&geom::height(bbox(*i))))
            || fonts.is_empty()
            || band.iter().any(|i| blocks[*i].fonts != *fonts)
            || band.windows(2).any(|w| bbox(w[1])[0] - bbox(w[0])[2] < 2.0 * em)
        {
            continue;
        }
        let column = |(at, title): (usize, &usize)| {
            let a = bbox(*title);
            let right = band.get(at + 1).map_or(f64::INFINITY, |next| bbox(*next)[0] - em);
            let fits = |i: &usize| *i != *title && (bbox(*i)[0] - a[0]).abs() <= 0.35 * em && bbox(*i)[2] <= right;
            let is_member =
                |i: &usize| fits(i) && matches!(blocks[*i].kind, Kind::Text | Kind::Image) && bbox(*i)[1] >= a[3];
            let mut members: Vec<usize> = free().filter(is_member).collect();
            members.sort_by(|i, j| geom::order(bbox(*i)[1], bbox(*j)[1]));
            let first = bbox(*members.first()?);
            if !(0.5 * em..=3.0 * em).contains(&(first[1] - a[3])) {
                return None;
            }
            let is_above = |i: &usize| {
                fits(i) && blocks[*i].kind == Kind::ParagraphTitle && (0.0..=2.0 * em).contains(&(a[1] - bbox(*i)[3]))
            };
            let mut group: Vec<usize> = free().filter(is_above).chain([*title]).collect();
            let run = members.chunk_by(|i, j| bbox(*j)[1] - bbox(*i)[3] <= 3.0 * em).next()?;
            group.extend(run);
            Some(group)
        };
        let Some(groups) = band.iter().enumerate().map(column).collect::<Option<Groups>>() else { continue };
        let members: Vec<usize> = groups.iter().flatten().copied().collect();
        let whole = hull(blocks, &members);
        let is_foreign =
            |i: &usize| !members.contains(i) && !super::is_marginal(&blocks[*i]) && geom::intersects(&whole, bbox(*i));
        if !body.iter().any(is_foreign) {
            found.extend(groups);
        }
    }
    found
}

/// Steps "a.", "b." and "c." with the numbered step that they belong to.
pub fn with_steps(blocks: &[Block], body: &[usize], used: &BTreeSet<usize>) -> Groups {
    let bbox = |i: usize| &blocks[i].bbox;
    let text = |i: usize| pyext::strip(&blocks[i].content);
    let texts: Vec<usize> = body
        .iter()
        .copied()
        .filter(|i| !used.contains(i) && blocks[*i].kind == Kind::Text && blocks[*i].angle == 0)
        .collect();
    let letter = |i: usize| text(i).bytes().next().unwrap_or(0);
    let mut steps: Vec<usize> = texts.iter().copied().filter(|i| re!(r"^[a-z][.)]\s").is_match(text(*i))).collect();
    steps.sort_by(|i, j| geom::by_top(bbox(*i), bbox(*j)));
    let mut found = Vec::new();
    for first in steps.iter().copied().filter(|i| letter(*i) == b'a') {
        let a = bbox(first);
        let em = geom::height(a);
        let mut run = vec![first];
        for step in &steps {
            let (last, b) = (run[run.len() - 1], bbox(*step));
            if b[1] <= bbox(last)[1] {
                continue;
            }
            if letter(*step) != letter(last) + 1
                || (b[0] - a[0]).abs() > 0.3 * em
                || !(-0.15 * em..=em).contains(&(b[1] - bbox(last)[3]))
            {
                break;
            }
            run.push(*step);
        }
        if run.len() < 3 {
            continue;
        }
        let number = |i: usize| {
            let found = re!(r"^(\d+)[.)]\s").captures(text(i))?;
            pyext::parse_int(found.get(1)?.as_str())
        };
        let is_parent = |i: &usize| {
            let b = bbox(*i);
            (0.5 * em..=4.0 * em).contains(&(a[0] - b[0]))
                && (-0.2 * em..=1.5 * em).contains(&(a[1] - b[3]))
                && number(*i).is_some()
        };
        let parents: Vec<usize> = texts.iter().copied().filter(is_parent).collect();
        let [parent] = parents[..] else { continue };
        let end = bbox(run[run.len() - 1])[3];
        let is_next = |i: &&usize| {
            let b = bbox(**i);
            let next = number(parent).map(|number| (number + 1).to_string()).unwrap_or_default();
            text(**i).strip_prefix(&*next).is_some_and(|rest| re!(r"^[.)]\s").is_match(rest))
                && (b[0] - bbox(parent)[0]).abs() <= 0.3 * em
                && (-0.2 * em..=2.0 * em).contains(&(b[1] - end))
        };
        if texts.iter().filter(is_next).count() == 1 {
            found.push([parent].into_iter().chain(run).collect());
        }
    }
    found
}

/// Images that serve as cards, side by side.
pub fn of_cards(blocks: &[Block], body: &[usize], used: &BTreeSet<usize>) -> Groups {
    let label = |i: usize| blocks[i].card_label.unwrap_or_default();
    let mut cards: Vec<usize> =
        body.iter().copied().filter(|i| !used.contains(i) && blocks[*i].card_label.is_some()).collect();
    cards.sort_by(|i, j| geom::order(label(*i)[1], label(*j)[1]));
    let mut rows: Groups = Vec::new();
    for i in cards {
        match rows.last_mut().filter(|row| geom::overlap_y(&label(i), &label(row[0])) >= 0.5) {
            Some(row) => row.push(i),
            None => rows.push(vec![i]),
        }
    }
    let are_peers = |i: &usize, j: &usize| {
        let (a, b) = (&blocks[*i].bbox, &blocks[*j].bbox);
        let width = geom::width(a).min(geom::width(b));
        (-0.05 * width..=0.5 * width).contains(&(b[0] - a[2]))
    };
    let mut found = Vec::new();
    for mut row in rows {
        row.sort_by(|i, j| geom::order(blocks[*i].bbox[0], blocks[*j].bbox[0]));
        found.extend(row.chunk_by(are_peers).filter(|peers| peers.len() >= 2).map(<[usize]>::to_vec));
    }
    found
}
