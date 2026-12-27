//! Titles and paragraphs in Chinese text whose stated heights are far too
//! large.

use std::sync::Arc;

use pyext::re;

use crate::evidence::is_bold_line;
use crate::geom::{self, BBox, Size};
use crate::graphics::strong;
use crate::lanes;
use crate::model::{Char, Id, Item, Kind, Line, Lines};

/// The box of what is seen of a line.
fn visible(line: &Line) -> BBox {
    geom::hull(line.chars.iter().filter_map(|c| c.tight.as_ref())).unwrap_or(line.ink_or_box())
}

fn is_free(line: &Line) -> bool {
    line.is_upright() && line.kind.is_none()
}

fn mark_text(lines: &mut Lines, run: &[Item]) {
    if run.len() < 2 || run.iter().map(|item| pyext::len(&lines[item.0].text)).sum::<usize>() < 35 {
        return;
    }
    let group = 1_000_000 + lines[run[0].0].source;
    for (id, _) in run {
        let line = &mut lines[*id];
        line.paragraph = Some(group);
        line.kind = Some(Kind::Text);
        line.cannot_be_title = true;
    }
}

/// Finds the titles, then the paragraphs, by the ink of the characters.
pub fn restore_bands(lines: &mut Lines, ids: &[Id], size: Size, containers: &[BBox], index: usize) {
    let chars: Vec<Arc<Char>> = ids.iter().flat_map(|id| lines[*id].chars.iter().cloned()).collect();
    if !strong::has_inflated_cjk(&chars) {
        return;
    }
    let em = geom::median(chars.iter().filter(|c| strong::is_ideograph(&c.text)).map(|c| geom::width(&c.bbox)));
    let heading =
        re!(r"^\s*(?:\d+[.、]\s*(?=[\u4e00-\u9fff])|[（(][一二三四五六七八九十]+[）)]|[一二三四五六七八九十]+、)");
    for id in ids {
        let line = &mut lines[*id];
        if !line.is_upright() || line.starts_caption || line.cannot_be_title {
            continue;
        }
        let count = pyext::len(&line.text);
        if index > 0 && line.is(Kind::DocTitle) && count > 25 && !is_bold_line(line) {
            line.kind = None;
        }
        let line = &lines[*id];
        let b = visible(line);
        let is_numbered = heading.is_match(&line.text) && count <= 40 && !re!(r"[。！？;；]").is_match(&line.text);
        let is_display = is_bold_line(line) && 1.5 * em <= geom::height(&b) && count <= 40;
        if line.kind.is_some()
            || containers.iter().any(|c| geom::share_in(&b, c) >= 0.8)
            || !is_numbered && !is_display
            || !(0.07 * size[1]..=0.92 * size[1]).contains(&geom::center_y(&b))
        {
            continue;
        }
        let follows = |other: &Id| {
            let l = &lines[*other];
            let gap = visible(l)[1] - b[3];
            other != id
                && is_free(l)
                && pyext::len(&l.text) >= 15
                && 0.0 < gap
                && gap <= 8.0 * em
                && (l.bbox[0] - line.bbox[0]).abs() <= 3.0 * em
        };
        if is_display || ids.iter().any(follows) {
            let line = &mut lines[*id];
            super::set_title(line, line.source);
        }
    }
    let is_text = |id: &&Id| {
        let l = &lines[**id];
        is_free(l)
            && l.paragraph.is_none()
            && !l.starts_caption
            && (re!(r"[\u4e00-\u9fff]").count(&l.text) >= 2
                || pyext::len(pyext::strip(&l.text)) <= 10 && re!(r"[^\W_]").is_match(&l.text))
    };
    let items: Vec<Item> = ids.iter().filter(is_text).map(|id| (*id, visible(&lines[*id]))).collect();
    if items.is_empty() {
        return;
    }
    for lane in lanes::infer(lines, &items, size[0], em, true) {
        let mut rows = lane.items.clone();
        rows.sort_by(|a, b| geom::by_top(&a.1, &b.1));
        let steps: Vec<f64> =
            rows.windows(2).map(|w| w[1].1[1] - w[0].1[1]).filter(|step| (em..=3.0 * em).contains(step)).collect();
        if steps.len() < 2 {
            continue;
        }
        let pitch = geom::median(steps);
        let width = lane.right - lane.left;
        let mut run: Vec<Item> = Vec::new();
        for (id, b) in rows {
            if let Some((last, a)) = run.last()
                && (b[1] - a[1] > 1.25 * pitch
                    || (b[0] - a[0]).abs() > 1.2 * em
                    || geom::width(a) < 0.8 * width
                    || lines[id].font != lines[*last].font)
            {
                mark_text(lines, &run);
                run.clear();
            }
            run.push((id, b));
        }
        mark_text(lines, &run);
    }
}
