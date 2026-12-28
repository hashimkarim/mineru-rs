//! Stage `drawn`: formulas as the shapes that go into PDF files.

use mathdraw::{Font, Paint, Shape, Step};
use serde_json::{Value, json};
use typeset::Color;

pub fn lines(path: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a readable file");
    let font = Font::new();
    let lines = text.lines().map(|line| {
        let formula: String = serde_json::from_str(line).expect("a formula");
        let drawn = |is_block| drawn(&font, &formula, is_block);
        json!({"formula": formula, "inline": drawn(false), "block": drawn(true)})
    });
    lines.collect()
}

fn drawn(font: &Font, formula: &str, is_block: bool) -> Option<Value> {
    font.is_text.set(false);
    let vector = typeset::Formula::new(font, formula, is_block, 10.5, "#1f2937")?;
    let shapes: Vec<Value> = vector.shapes().iter().map(shape).collect::<Option<_>>()?;
    let size = json!([vector.width, vector.height, vector.ascent, vector.descent, vector.axis, vector.is_multiline]);
    let (left, top) = vector.origin();
    Some(json!({"size": size, "at": [1, 0, 0, -1, -left, top + vector.height], "shapes": shapes}))
}

fn shape(shape: &Shape) -> Option<Value> {
    let color = |text: &Option<String>| match text.as_deref() {
        None | Some("none") => Some(Value::Null),
        Some(text) => Color::read(text).map(|color| json!(color.0)),
    };
    let paint = |paint: &Paint| Some(json!([color(&paint.fill)?, color(&paint.stroke)?, paint.width]));
    Some(match shape {
        Shape::Group(shapes) => Value::Array(shapes.iter().map(self::shape).collect::<Option<_>>()?),
        Shape::Rect(rect, own) => json!({"rect": rect, "paint": paint(own)?}),
        Shape::Path(steps, own) => {
            let (mut points, mut kinds) = (Vec::new(), Vec::new());
            for step in steps {
                let (kind, values) = match step {
                    Step::Move(x, y) => (0, vec![*x, *y]),
                    Step::Line(x, y) => (1, vec![*x, *y]),
                    Step::Curve(values) => (2, values.to_vec()),
                    Step::Close => (3, Vec::new()),
                };
                kinds.push(kind);
                points.extend(values);
            }
            json!({"path": points, "steps": kinds, "paint": paint(own)?})
        }
    })
}
