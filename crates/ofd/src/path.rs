//! Drawn paths, and the straight lines in them that may be those of tables: the
//! port of `path.py`.

use crate::geometry::{Affine, BBox, Point, common};
use crate::package::{is_false, is_true};
use crate::vector::VectorPath;
use crate::{Result, limit};

/// For all paths of a file together.
const MAX_COMMANDS: usize = 2_000_000;
const MAX_TOKENS: usize = MAX_COMMANDS * 8;

#[derive(Default)]
pub struct Budget {
    commands: usize,
    tokens: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Move([f64; 2]),
    Line([f64; 2]),
    Quadratic([f64; 4]),
    Cubic([f64; 6]),
    Arc([f64; 7]),
    Close,
}

impl Command {
    fn new(name: &str, values: &[f64]) -> Option<Self> {
        Some(match name {
            "S" | "M" => Self::Move(values.try_into().ok()?),
            "L" | "CM" => Self::Line(values.try_into().ok()?),
            "Q" => Self::Quadratic(values.try_into().ok()?),
            "B" => Self::Cubic(values.try_into().ok()?),
            _ => {
                let arc: [f64; 7] = values.try_into().ok()?;
                let is_flag = |value: f64| value == 0.0 || value == 1.0;
                (arc[0] >= 0.0 && arc[1] >= 0.0 && is_flag(arc[3]) && is_flag(arc[4])).then_some(Self::Arc(arc))?
            }
        })
    }
}

/// How many numbers follow a command.
fn arity(name: &str) -> usize {
    match name {
        "Q" => 4,
        "B" => 6,
        "A" => 7,
        "C" => 0,
        _ => 2,
    }
}

/// Reads a path (`AbbreviatedData`). `None` if there is any mistake in it or
/// nothing at all.
pub fn parse(text: &str, budget: &mut Budget) -> Result<Option<Vec<Command>>> {
    let re = pyext::re!(r"CM|[SMLQBAC]|[-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?");
    let mut out = Vec::new();
    let mut current: Option<&str> = None;
    let mut values = Vec::new();
    let mut is_pending = false;
    let mut end = 0;
    while let Some(range) = re.find_from(text, end) {
        budget.tokens += 1;
        if budget.tokens > MAX_TOKENS {
            return limit("max_path_tokens");
        }
        if !text[end..range.start].trim_matches([' ', '\t', '\r', '\n', ',']).is_empty() {
            return Ok(None);
        }
        end = range.end;
        let token = &text[range];
        if token.starts_with(|c: char| c.is_ascii_uppercase()) {
            if !values.is_empty() {
                return Ok(None);
            }
            budget.commands += 1;
            if budget.commands > MAX_COMMANDS {
                return limit("max_path_commands");
            }
            is_pending = token != "C";
            current = is_pending.then_some(token);
            if !is_pending {
                out.push(Command::Close);
            }
            continue;
        }
        let number = pyext::parse_float(token).filter(|number| number.is_finite());
        let (Some(name), Some(number)) = (current, number) else { return Ok(None) };
        values.push(number);
        if values.len() == arity(name) {
            let Some(command) = Command::new(name, &values) else { return Ok(None) };
            out.push(command);
            values.clear();
            is_pending = false;
        }
    }
    let is_complete = !is_pending && values.is_empty() && pyext::strip(&text[end..]).is_empty() && !out.is_empty();
    Ok(is_complete.then_some(out))
}

/// The straight parts of a path as they are on the page.
fn segments(commands: &[Command], transform: &Affine) -> Vec<[Point; 2]> {
    let mut out = Vec::new();
    let (mut current, mut start): (Option<Point>, Option<Point>) = (None, None);
    for command in commands {
        match *command {
            Command::Close => {
                if let (Some(from), Some(to)) = (current, start)
                    && from != to
                {
                    out.push([transform.apply(from), transform.apply(to)]);
                }
                current = start;
            }
            Command::Move(to) => (current, start) = (Some(to), Some(to)),
            Command::Line(to) => {
                out.extend(current.map(|from| [transform.apply(from), transform.apply(to)]));
                current = Some(to);
            }
            Command::Quadratic([.., x, y]) | Command::Cubic([.., x, y]) | Command::Arc([.., x, y]) => {
                current = Some([x, y]);
            }
        }
    }
    out
}

/// A level or upright line.
#[derive(Clone, Debug, PartialEq)]
pub struct AxisLine {
    pub bbox: BBox,
    pub is_level: bool,
    pub width: f64,
    pub order: usize,
}

/// The line between two points, if it is level or upright.
fn axis_box([a, b]: [Point; 2], width: f64) -> Option<(BBox, bool)> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = pyext::hypot(dx, dy);
    if length <= 0.0 {
        return None;
    }
    let tolerance = (0.02 * length).max(0.2);
    let half = width.max(0.1) / 2.0;
    let [x0, y0, x1, y1] = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
    if dy.abs() <= tolerance {
        Some(([x0, y0 - half, x1, y1 + half], true))
    } else {
        (dx.abs() <= tolerance).then_some(([x0 - half, y0, x1 + half, y1], false))
    }
}

/// The box of a filled rectangle that is thin enough to be a line.
fn thin_box(commands: &[Command], segments: &[[Point; 2]]) -> Option<BBox> {
    if segments.len() != 4 || commands.last() != Some(&Command::Close) {
        return None;
    }
    let mut points: Vec<Point> = Vec::new();
    for point in segments.as_flattened() {
        if !points.contains(point) {
            points.push(*point);
        }
    }
    let axis = |i: usize| {
        let mut values: Vec<f64> = points.iter().map(|point| point[i]).collect();
        values.sort_by(f64::total_cmp);
        values.dedup();
        <[f64; 2]>::try_from(values).ok()
    };
    let ([x0, x1], [y0, y1]) = (axis(0)?, axis(1)?);
    let is_slanted = segments.iter().any(|[a, b]| a[0] != b[0] && a[1] != b[1]);
    let [short, long] = [(x1 - x0).min(y1 - y0), (x1 - x0).max(y1 - y0)];
    (points.len() == 4 && !is_slanted && short > 0.0 && long >= 5.0 * short).then_some([x0, y0, x1, y1])
}

/// The level and upright lines that a path draws.
pub fn axis_lines(path: &VectorPath, order: usize) -> Vec<AxisLine> {
    let is_curved = |command: &Command| matches!(command, Command::Quadratic(_) | Command::Cubic(_) | Command::Arc(_));
    if path.commands.iter().any(is_curved) {
        return Vec::new();
    }
    let style = &path.style;
    let segments = segments(&path.commands, &path.transform);
    let is_stroked = !is_false(style.stroke.as_deref().unwrap_or("true"));
    let is_filled = is_true(style.fill.as_deref().unwrap_or("false"));
    let line = |bbox: BBox, is_level: bool, width: f64| {
        common(bbox, path.boundary).map(|bbox| AxisLine { bbox, is_level, width, order })
    };
    if !is_stroked {
        let thin = thin_box(&path.commands, &segments).filter(|_| is_filled);
        let lines = thin.and_then(|[x0, y0, x1, y1]| {
            let (dx, dy) = (x1 - x0, y1 - y0);
            line([x0, y0, x1, y1], dx >= dy, dx.min(dy))
        });
        return lines.into_iter().collect();
    }
    let width = style.width.as_deref().filter(|width| !width.is_empty()).map_or(Some(0.353), pyext::parse_float);
    let Affine { a, b, c, d, .. } = path.transform;
    let width = width.map_or(0.353, |width| width.max(0.1)) * pyext::hypot(a, b).max(pyext::hypot(c, d));
    let boxes = segments.into_iter().filter_map(|segment| axis_box(segment, width));
    boxes.filter_map(|(bbox, is_level)| line(bbox, is_level, width)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands() {
        let read = |text| parse(text, &mut Budget::default()).unwrap();
        let expected =
            [Command::Move([1.0, 2.0]), Command::Line([3.0, 4.0]), Command::Line([5.0, 6.0]), Command::Close];
        assert_eq!(read("M 1,2 L3 4 5 6C").unwrap(), expected);
        assert_eq!(read("M1-2").unwrap(), [Command::Move([1.0, -2.0])]);
        for text in ["", "M 1", "M 1 2 x", "1 2", "M 1 2 L", "M 1 2 C 3 4", "A 1 1 0 2 0 1 1"] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn lines() {
        let line = axis_box([[0.0, 1.0], [10.0, 1.1]], 0.0).unwrap();
        assert_eq!(line, ([0.0, 0.95, 10.0, 1.1500000000000001], true));
        assert_eq!(axis_box([[0.0, 0.0], [5.0, 5.0]], 1.0), None);
        let commands = parse("M 0 0 L 9 0 L 9 1 L 0 1 C", &mut Budget::default()).unwrap().unwrap();
        assert_eq!(thin_box(&commands, &segments(&commands, &Affine::NONE)), Some([0.0, 0.0, 9.0, 1.0]));
    }
}
