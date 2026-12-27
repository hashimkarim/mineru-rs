//! Formulas that are really lines of a program: the port of
//! `layout_program_risk.py`.

use std::collections::BTreeSet;

use blocks::block::{Block, Kind};
use pyext::re;

use super::is_upright;
use crate::geom::{self, BBox, Size};
use crate::model::Line;

pub fn is_statement(text: &str) -> bool {
    re!(r"(?i)\b(?:if|for|while|switch)\s*[(\[]|\b(?:int|void|float|double|const|constexpr|template|struct|class)\s+[A-Za-z_*&][^。！？]{0,90}[();{=]|\breturn\b[^.;。]{0,50};|\b\w+(?:\[[^\]]+\])?\s*=(?!=)[^;。！]{1,85};")
        .is_match(text)
}

/// Lines that steer a program and have others around them, in shares of the page.
pub fn controls(lines: &[&Line], size: Size) -> Vec<BBox> {
    let is_control = |line: &&&Line| {
        let start = pyext::slice(pyext::lstrip(&line.text), 0, 6).to_lowercase();
        line.is_upright()
            && ["if", "for", "while", "switch"].iter().any(|word| start.starts_with(word))
            && re!(r"(?i)^(?:for|if|while|switch)\s*[\[(].*(?:==|\+\+|&&|\|\||;.*;|\]\s*;|\)\s*\{)")
                .is_match(pyext::strip(&line.text))
    };
    let controls: Vec<BBox> = lines.iter().filter(is_control).map(|l| l.ink_or_box()).collect();
    if controls.is_empty() {
        return controls;
    }
    let statements: Vec<BBox> =
        lines.iter().filter(|l| l.is_upright() && is_statement(&l.text)).map(|l| l.ink_or_box()).collect();
    let has_company = |b: &BBox| {
        let is_near = |o: &&BBox| (o[1] - b[1]).abs() <= 0.07 * size[1] && geom::overlap_x(b, o) >= 0.55;
        let rows: BTreeSet<i64> = statements.iter().filter(is_near).map(|o| tenths(o[1])).collect();
        rows.len() >= 3
    };
    let place = |b: BBox| [b[0] / size[0], b[1] / size[1], b[2] / size[0], b[3] / size[1]];
    controls.into_iter().filter(has_company).map(place).collect()
}

fn tenths(v: f64) -> i64 {
    (pyext::round_n(v, 1) * 10.0).round() as i64
}

/// Whether a formula between statements covers a line that steers a program.
pub fn is_in_equation(blocks: &[Block], controls: &[BBox]) -> bool {
    if controls.is_empty() {
        return false;
    }
    let (mut statements, mut endings) = (Vec::new(), Vec::new());
    for block in blocks {
        let Some(b) = block.bbox else { continue };
        if !matches!(block.kind, Kind::Text | Kind::ParagraphTitle | Kind::DocTitle) || !is_upright(block) {
            continue;
        }
        let text = block.plain();
        let text = pyext::strip(&text);
        if pyext::len(text) < 900 && !text.starts_with("//") && is_statement(text) {
            statements.push(b);
            endings.push(b);
        } else if re!(r"^[}\]);\s]+\Z").is_match(text) {
            endings.push(b);
        }
    }
    let equations = blocks.iter().filter(|b| b.kind == Kind::Equation && is_upright(b)).filter_map(|b| b.bbox);
    equations.into_iter().any(|eq| {
        let is_before = |b: &BBox| b[1] < eq[1] && (b[3] - eq[1]).abs() <= 0.06 && geom::overlap_x(b, &eq) >= 0.5;
        let is_after = |b: &BBox| b[1] >= eq[1] && (b[1] - eq[3]).abs() <= 0.06 && geom::overlap_x(b, &eq) >= 0.4;
        statements.iter().any(is_before)
            && endings.iter().any(is_after)
            && controls.iter().any(|b| geom::share_in(b, &eq) >= 0.75)
    })
}
