//! Joins captions, titles and headers, and splits notes: the port of
//! `text_assembly/annotations.py`.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use super::{Around, FIGURE, Joined, build, join_blocks};
use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, fonts_agree, is_structural_gap};
use crate::model::{Id, Kind, Line, Lines};
use crate::references::text_of_members;

fn height(line: &Line) -> f64 {
    lanes::scale(line, &line.bbox)
}

/// The lines of a block from the top.
fn sorted_lines(lines: &Lines, block: &Block) -> Vec<Id> {
    let mut ids = block.lines.clone();
    ids.sort_by(|a, b| geom::by_top(&lines[*a].bbox, &lines[*b].bbox));
    ids
}

/// Splits the notes below a figure from the sources and the text below them.
pub fn split_notes(lines: &Lines, blocks: Vec<Block>, images: &[BBox]) -> Vec<Block> {
    let is_note =
        |l: &Line| re!(r"(?i)^\s*(?:notes?|注|备注|sources?|资料来源|数据来源|来源)\s*[:：]").is_match(&l.text);
    let is_source = |l: &Line| re!(r"(?i)^\s*(?:sources?|资料来源|数据来源|来源)\s*[:：]").is_match(&l.text);
    let split = |block: &Block| -> Option<Vec<Block>> {
        let ids = sorted_lines(lines, block);
        let rows = lines.view(&ids);
        if block.kind != Kind::Text || rows.len() < 2 || !is_note(rows[0]) {
            return None;
        }
        let em = geom::median(rows.iter().map(|l| height(l)));
        let is_below = |image: &BBox| {
            (0.0..=6.0 * em).contains(&(block.bbox[1] - image[3])) && geom::overlap_x(&block.bbox, image) >= 0.65
        };
        if !images.iter().any(is_below) {
            return None;
        }
        let mut cuts: BTreeSet<usize> = (1..rows.len()).filter(|i| is_source(rows[*i])).collect();
        let is_body = |i: &usize| height(rows[*i]) >= 1.2 * height(rows[0]) && !is_note(rows[*i]);
        cuts.extend((1..rows.len()).find(is_body));
        if cuts.is_empty() {
            return None;
        }
        cuts.extend([0, rows.len()]);
        let cuts: Vec<usize> = cuts.into_iter().collect();
        let part = |cut: &[usize]| {
            let members = &rows[cut[0]..cut[1]];
            let mut part = block.clone();
            part.bbox = geom::hull(members.iter().map(|l| &l.bbox)).unwrap_or(block.bbox);
            part.content = text_of_members(members);
            part.lines = ids[cut[0]..cut[1]].to_vec();
            part.local_lines = members.iter().map(|l| l.bbox).collect();
            part.local_inks = members.iter().map(|l| l.ink_or_box()).collect();
            part.heights = members.iter().map(|l| height(l)).collect();
            part.fonts = members.iter().filter_map(|l| l.font.clone()).collect();
            part.fonts.sort();
            part.fonts.dedup();
            part
        };
        Some(cuts.windows(2).map(part).collect())
    };
    blocks.into_iter().flat_map(|block| split(&block).unwrap_or_else(|| vec![block])).collect()
}

/// The figures, and those side by side as one.
fn figure_groups(images: &[BBox], em: f64) -> Vec<BBox> {
    let are_beside = |a: &BBox, b: &BBox| {
        let common = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
        common / geom::height(a).min(geom::height(b)).max(0.1) >= 0.7
            && (a[0].max(b[0]) - a[2].min(b[2])).max(0.0) <= 2.0 * em
    };
    let groups = crate::merging::components(images.len(), |i, j| are_beside(&images[i], &images[j]));
    let wide = groups.iter().filter(|group| group.len() >= 2);
    let wide = wide.filter_map(|group| geom::hull(group.iter().map(|i| &images[*i])));
    images.iter().copied().chain(wide).collect()
}

fn is_below_figure(b: &BBox, image: &BBox, em: f64, reach: f64) -> bool {
    let (whole, width) = (geom::width(image).max(0.1), geom::width(b).max(0.1));
    geom::center_y(b) >= image[3] - 0.25 * em
        && (b[1] - image[3]).max(0.0) <= reach * em
        && geom::overlap_x(b, image) >= 0.35
        && (geom::center_x(b) - geom::center_x(image)).abs() <= 0.35 * whole.max(width)
        && width <= 1.75 * whole
}

/// Whether text stands so far below a caption that it is something else.
fn is_apart(caption: &Block, text: &Block) -> bool {
    let rows = |block: &Block| {
        let mut rows: Vec<(BBox, f64)> = block.local_lines.iter().copied().zip(block.heights.iter().copied()).collect();
        rows.sort_by(|a, b| geom::by_top(&a.0, &b.0));
        (block.local_lines.len() == block.heights.len()).then_some(rows)
    };
    let (Some(above), Some(below)) = (rows(caption), rows(text)) else { return false };
    let (Some((a, first)), Some((b, second))) = (above.last(), below.first()) else { return false };
    let gaps: Vec<f64> = above.windows(2).map(|w| (w[1].0[1] - (w[0].0[1] + w[0].1)).max(0.0)).collect();
    let usual = geom::median(gaps.iter().copied());
    let spread = geom::median(gaps.iter().map(|gap| (gap - usual).abs()));
    is_structural_gap(*first, *second, b[1] - (a[1] + first), usual, spread, caption.fonts_conflict(text))
}

/// Whether text continues a caption.
fn continues_caption(lines: &Lines, caption: &Block, text: &Block, em: f64) -> bool {
    if text.place.breaks.is_protected && pyext::rstrip(&caption.content).ends_with([')', '）']) {
        return false;
    }
    let (a, b, page_em) = (&caption.bbox, &text.bbox, em);
    let em = if caption.heights.is_empty() { em } else { geom::median(caption.heights.iter().copied()) };
    let highest = geom::largest(text.heights.iter().copied());
    let is_small = text.heights.len() <= 2 && highest.is_some_and(|height| height <= 1.1 * em);
    if text.kind == Kind::ParagraphTitle {
        let is_bold = |id: &Id| lines[*id].weight.is_some_and(|weight| weight >= 600.0);
        if !is_small || !caption.shares_font(text) || text.lines.iter().any(is_bold) {
            return false;
        }
    }
    let shift = (geom::center_x(b) - geom::center_x(a)).abs();
    let is_centered = is_small
        && b[0] >= a[0] - 0.25 * em
        && b[2] <= a[2] + 0.25 * em
        && shift <= 2.0 * em
        && (-0.25 * em..=0.5 * em).contains(&(b[1] - a[3]));
    if b[0] < a[0] - page_em && shift > 0.25 * geom::width(b).max(geom::width(a)) {
        return false;
    }
    let is_aligned = || geom::overlap_x(a, b) >= 0.75 && (a[0] - b[0]).abs() <= page_em;
    if !is_centered && !caption.shares_lane(text, page_em) && !is_aligned() {
        return false;
    }
    let lowest = geom::smallest(text.heights.iter().copied());
    if geom::center_y(b) <= geom::center_y(a)
        || is_apart(caption, text)
        || lowest.is_some_and(|height| height >= 1.15 * em) && b[1] - a[3] >= 0.5 * em
    {
        return false;
    }
    let reach = if pyext::lstrip(&text.content).starts_with(['(', '（']) { em } else { 0.5 * page_em };
    (b[1] - a[3]).max(0.0) <= reach && geom::overlap_x(a, b) >= 0.35 && (is_centered || !caption.fonts_conflict(text))
}

/// Joins the captions of figures with their next rows. `grids` are tables of
/// numbers, which may be charts.
pub fn join_captions(lines: &Lines, mut blocks: Vec<Block>, images: &[BBox], grids: &[BBox]) -> Vec<Block> {
    let mut is_first = true;
    while !images.is_empty() {
        let is_text = |i: &usize| matches!(blocks[*i].kind, Kind::Text | Kind::ParagraphTitle);
        let texts: Vec<usize> = (0..blocks.len()).filter(is_text).collect();
        let heights: Vec<f64> = texts.iter().flat_map(|i| blocks[*i].heights.iter().copied()).collect();
        let em = if heights.is_empty() { 1.0 } else { geom::median(heights) };
        let figures = figure_groups(images, em);
        let is_caption = |i: &usize| {
            let Block { content, bbox, .. } = &blocks[*i];
            let has_ended = || re!(r#"[.!?。！？][\])’"']*$"#).is_match(pyext::rstrip(content));
            re!(FIGURE).is_match(pyext::strip(content))
                && (is_first || !has_ended())
                && (figures.iter().any(|b| is_below_figure(bbox, b, em, 2.5))
                    || re!(r"(?i)\b(?:graph|chart|plot)\b").is_match(content)
                        && grids.iter().any(|b| is_below_figure(bbox, b, em, 4.0)))
        };
        let mut captions: BTreeMap<usize, Vec<usize>> =
            texts.iter().copied().filter(is_caption).map(|i| (i, Vec::new())).collect();
        for i in &texts {
            if captions.contains_key(i) {
                continue;
            }
            let distance = |j: &usize| {
                let (a, b) = (&blocks[*j].bbox, &blocks[*i].bbox);
                (geom::center_y(b) - geom::center_y(a), (geom::center_x(b) - geom::center_x(a)).abs())
            };
            let own = captions.keys().copied().filter(|j| continues_caption(lines, &blocks[*j], &blocks[*i], em));
            let nearest = own.min_by(|j, k| {
                let (a, b) = (distance(j), distance(k));
                geom::order(a.0, b.0).then(geom::order(a.1, b.1))
            });
            if let Some(tails) = nearest.and_then(|j| captions.get_mut(&j)) {
                tails.push(*i);
            }
        }
        let mut joined = Joined::default();
        for (caption, tails) in captions.into_iter().filter(|(_, tails)| !tails.is_empty()) {
            let members: Vec<usize> = [caption].into_iter().chain(tails).collect();
            joined.put(caption, join_blocks(&blocks, &members, false), &members);
        }
        if joined.used.is_empty() {
            break;
        }
        blocks = joined.finish(blocks);
        is_first = false;
    }
    blocks
}

/// Joins the rows of titles.
pub fn join_titles(lines: &Lines, blocks: Vec<Block>) -> Vec<Block> {
    let goes_on = |first: &Block, second: &Block| {
        let last = first.lines.last().map(|id| &lines[*id]);
        let next = second.lines.first().map(|id| &lines[*id]);
        let band = next.and_then(|l| l.title_band);
        let shares_band = band.is_some() && last.is_some_and(|l| l.title_band == band);
        if second.kind == Kind::ParagraphTitle
            && next.is_some_and(|l| l.is_section_title)
            && band.is_some()
            && !shares_band
        {
            return false;
        }
        let em = first.em().max(second.em());
        let mut gap = second.bbox[1] - first.bbox[3];
        if gap < -0.2 * em
            && first.has_ink
            && second.has_ink
            && let (Some(above), Some(below)) = (first.local_inks.last(), second.local_inks.first())
        {
            gap = below[1] - above[3];
        }
        let is_one =
            shares_band && last.is_some_and(|l| l.is_structural_title) && next.is_some_and(|l| l.is_structural_title);
        (-0.2 * em..=if is_one { 1.0 } else { 0.4 } * em).contains(&gap)
            && geom::overlap_x(&first.bbox, &second.bbox) >= 0.2
            && (is_one || !first.fonts_conflict(second))
    };
    let mut joined = Joined::default();
    for kind in [Kind::DocTitle, Kind::ParagraphTitle] {
        let mut titles: Vec<usize> = (0..blocks.len()).filter(|i| blocks[*i].kind == kind).collect();
        titles.sort_by(|i, j| geom::by_top(&blocks[*i].bbox, &blocks[*j].bbox));
        for group in titles.chunk_by(|i, j| goes_on(&blocks[*i], &blocks[*j])).filter(|group| group.len() >= 2) {
            joined.put(group[0], join_blocks(&blocks, group, false), group);
        }
    }
    joined.finish(blocks)
}

/// Joins the parts of a header or footer that was split into its letters.
pub fn join_headers(blocks: Vec<Block>) -> Vec<Block> {
    let mut rows: BTreeMap<(i32, i64), Vec<usize>> = BTreeMap::new();
    for (i, block) in blocks.iter().enumerate() {
        if let Some(row) = block.place.row.filter(|_| matches!(block.kind, Kind::Header | Kind::Footer)) {
            rows.entry((block.angle, row)).or_default().push(i);
        }
    }
    let mut joined = Joined::default();
    for mut row in rows.into_values() {
        row.sort_by(|i, j| geom::order(blocks[*i].bbox[0], blocks[*j].bbox[0]));
        row.retain(|i| blocks[*i].kind != Kind::Header || geom::width(&blocks[*i].bbox) <= 1.25 * blocks[*i].em());
        let is_next = |i: &usize, j: &usize| {
            let (a, b) = (&blocks[*i], &blocks[*j]);
            b.bbox[0] - a.bbox[2] <= 4.0 * a.em().max(b.em()) && geom::overlap_y(&a.bbox, &b.bbox) >= 0.5
        };
        for part in row.chunk_by(is_next).filter(|part| part.len() >= 2) {
            joined.put(part[0], join_blocks(&blocks, part, true), part);
        }
    }
    joined.finish(blocks)
}

/// Joins each of four columns with authors below the title of a paper.
pub fn join_front_columns(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let [width, height] = size;
    let titles = blocks.iter().filter(|b| b.kind == Kind::DocTitle);
    let Some(top) = geom::largest(titles.map(|b| b.bbox[3])) else { return blocks };
    if width <= 0.0 || height <= 0.0 {
        return blocks;
    }
    let bbox = |i: &usize| &blocks[*i].bbox;
    let is_candidate = |i: &usize| {
        let b = bbox(i);
        blocks[*i].kind == Kind::Text
            && top < b[1]
            && b[3] <= (0.4 * height).min(top + 0.22 * height)
            && geom::width(b) <= 0.32 * width
            && geom::height(b) <= 0.035 * height
    };
    let candidates: Vec<usize> = (0..blocks.len()).filter(is_candidate).collect();
    if candidates.len() < 9 {
        return blocks;
    }
    let em = geom::median(candidates.iter().map(|i| geom::height(bbox(i))));
    let middle = |row: &[usize]| geom::median(row.iter().map(|i| geom::center_y(bbox(i))));
    let mut sorted = candidates.clone();
    sorted.sort_by(|i, j| {
        geom::order(geom::center_y(bbox(i)), geom::center_y(bbox(j))).then(geom::order(bbox(i)[0], bbox(j)[0]))
    });
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for i in sorted {
        let y = geom::center_y(bbox(&i));
        match rows.iter_mut().find(|row| (y - middle(row)).abs() <= 0.6 * em) {
            Some(row) => row.push(i),
            None => rows.push(vec![i]),
        }
    }
    let whole = |row: &[usize]| geom::hull(row.iter().map(bbox)).unwrap_or_default();
    rows.retain(|row| (3..=6).contains(&row.len()) && geom::width(&whole(row)) >= 0.55 * width);
    let widest = rows.iter().min_by(|a, b| b.len().cmp(&a.len()).then(geom::order(middle(a), middle(b))));
    let Some(widest) = widest.filter(|row| rows.len() >= 2 && row.len() == 4) else { return blocks };
    let mut centers: Vec<f64> = widest.iter().map(|i| geom::center_x(bbox(i))).collect();
    centers.sort_by(|a, b| geom::order(*a, *b));
    let bounds: Vec<f64> = centers.windows(2).map(|w| 0.5 * (w[0] + w[1])).collect();
    let band = geom::hull(rows.iter().map(|row| whole(row)).collect::<Vec<_>>().iter()).unwrap_or_default();
    let mut columns = vec![Vec::new(); 4];
    for i in candidates {
        let b = bbox(&i);
        if (band[1] - em..=band[3] + em).contains(&geom::center_y(b)) {
            columns[bounds.iter().filter(|bound| geom::center_x(b) > **bound).count()].push(i);
        }
    }
    if columns.iter().any(|column| column.len() < 3) {
        return blocks;
    }
    let mut joined = Joined::default();
    for mut column in columns {
        column.sort_by(|i, j| geom::by_top(bbox(i), bbox(j)));
        joined.put(column[0], join_blocks(&blocks, &column, false), &column);
    }
    joined.finish(blocks)
}

/// Joins bold rows with the text that goes on right below them, where a page
/// has several.
pub fn join_repeated_titles(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let mut pairs: Vec<(usize, usize, f64)> = Vec::new();
    for (i, title) in blocks.iter().enumerate() {
        let (a, width) = (&title.bbox, geom::upright_size(size, title.angle)[0]);
        let em = geom::median(title.heights.iter().copied());
        if title.kind != Kind::ParagraphTitle
            || title.local_lines.len() < 2
            || title.fonts.is_empty()
            || em <= 0.0
            || geom::width(a) > 0.55 * width
        {
            continue;
        }
        let goes_on = |j: &usize| {
            let (text, b) = (&blocks[*j], &blocks[*j].bbox);
            text.kind == Kind::Text
                && text.angle == title.angle
                && title.fonts_conflict(text)
                && geom::width(b) <= 0.6 * width
                && (-0.25 * em..=0.6 * em).contains(&(b[1] - a[3]))
                && (b[0] - a[0]).abs() <= 0.75 * em
        };
        let texts = (0..blocks.len()).filter(goes_on);
        pairs.extend(geom::first_min(texts, |j| (blocks[*j].bbox[1] - a[3]).max(0.0)).map(|j| (i, j, em)));
    }
    let mut joined = Joined::default();
    for (title, text, em) in &pairs {
        let is_alike = |(other, _, height): &&(usize, usize, f64)| {
            (blocks[*other].bbox[0] - blocks[*title].bbox[0]).abs() <= em.max(*height)
                && (0.75..=1.25).contains(&(height / em))
        };
        if pairs.iter().filter(is_alike).count() >= 2 && !joined.used.contains(title) && !joined.used.contains(text) {
            let mut block = join_blocks(&blocks, &[*title, *text], false);
            block.kind = Kind::Text;
            joined.put(*title.min(text), block, &[*title, *text]);
        }
    }
    joined.finish(blocks)
}

/// Rebuilds paragraphs that run around a caption and then below it.
pub fn restore_around_captions(lines: &Lines, blocks: Vec<Block>, images: &[BBox], size: Size) -> Vec<Block> {
    let captions: Vec<(usize, BBox)> =
        blocks.iter().enumerate().filter(|(_, b)| re!(FIGURE).is_match(&b.content)).map(|(i, b)| (i, b.bbox)).collect();
    let mut next = blocks.len();
    let mut output: Vec<(usize, Block)> = blocks.into_iter().enumerate().collect();
    let around = Around { size, ..Around::default() };
    for (caption, c) in captions {
        for key in output.iter().map(|(key, _)| *key).collect::<Vec<_>>() {
            let Some((_, block)) = output.iter().find(|(other, _)| *other == key) else { continue };
            let ids = sorted_lines(lines, block);
            let rows = lines.view(&ids);
            if block.kind != Kind::Text
                || key == caption
                || rows.len() < 3
                || rows.iter().any(|l| l.angle != 0 || l.paragraph.is_some() || l.kind.is_some())
            {
                continue;
            }
            let em = geom::median(rows.iter().map(|l| height(l)));
            let is_below =
                |image: &BBox| (0.0..=3.0 * em).contains(&(c[1] - image[3])) && geom::overlap_x(&c, image) >= 0.75;
            if !images.iter().any(is_below) {
                continue;
            }
            // Text to the right of the caption is read as in a mirror.
            let is_right = rows[0].bbox[0] >= c[2] - 0.25 * em;
            let local = |b: &BBox| if is_right { [size[0] - b[2], b[1], size[0] - b[0], b[3]] } else { *b };
            let whole = |ids: &[Id]| {
                let boxes: Vec<BBox> = ids.iter().map(|id| local(&lines[*id].bbox)).collect();
                geom::hull(&boxes).unwrap_or_default()
            };
            let edge = local(&c)[0];
            let is_wide = |l: &&Line| l.bbox[1] >= c[3] - 0.25 * em && local(&l.bbox)[2] > edge + 3.0 * em;
            let Some(cut) = rows.iter().position(is_wide).filter(|cut| *cut >= 2) else { continue };
            let (mut narrow, wide) = (ids[..cut].to_vec(), &ids[cut..]);
            let (mut a, b) = (whole(&narrow), local(&rows[cut].bbox));
            if a[2] > edge + 0.25 * em
                || a[3] <= c[1]
                || !(c[3] - 0.25 * em..=c[3] + em).contains(&b[1])
                || (b[0] - a[0]).abs() > 0.5 * em
                || geom::width(&b) < 1.5 * geom::width(&a)
            {
                continue;
            }
            let mut used = vec![key];
            let mut first = block;
            loop {
                let breaks = &first.place.breaks;
                if breaks.is_explicit || breaks.by_rule || breaks.by_shape {
                    break;
                }
                let is_above = |(other, block): &&(usize, Block)| {
                    let own = local(&block.bbox);
                    !used.contains(other)
                        && block.kind == Kind::Text
                        && !block.lines.is_empty()
                        && (own[0] - a[0]).abs() <= 0.5 * em
                        && own[2] <= edge + 0.25 * em
                        && (0.0..=0.6 * em).contains(&(a[1] - block.bbox[3]))
                };
                let above = geom::first_max(output.iter().filter(is_above), |(_, block)| block.bbox[3]);
                let Some((other, previous)) = above else { break };
                let last = &lines[previous.lines[previous.lines.len() - 1]];
                let has_ended = re!(r#"[.!?。！？][\])’"']*$"#).is_match(pyext::rstrip(&previous.content));
                if last.ends_paragraph || has_ended || !fonts_agree(last, &lines[narrow[0]]) {
                    break;
                }
                used.push(*other);
                narrow = previous.lines.iter().chain(&narrow).copied().collect();
                a = whole(&narrow);
                first = previous;
            }
            let mut rebuilt = build(lines, &narrow, &around);
            let mut below = build(lines, wide, &around);
            if let Some(first) = below.first_mut() {
                first.place.breaks.by_shape = true;
            }
            rebuilt.append(&mut below);
            output.retain(|(other, _)| !used.contains(other));
            for mut block in rebuilt {
                block.obstacles = vec![c];
                output.push((next, block));
                next += 1;
            }
        }
    }
    output.into_iter().map(|(_, block)| block).collect()
}
