use native::model::{Id, Kind, Line, Lines};
use native::{merging, scripts};
use serde_json::{Value, json};

use crate::{lines, tables};

pub fn line(l: &Line) -> Value {
    let mut value = lines::line(l);
    value["kind"] = json!(l.kind.map(Kind::name));
    value["compact"] = json!(l.is_compact_formula);
    value["paragraph"] = json!(l.paragraph);
    value["title"] = json!([l.title_band, l.is_structural_title, l.is_section_title, l.cannot_be_title]);
    value["words"] = json!(l.math_words);
    value["caption"] = json!(l.starts_caption);
    value["label"] = json!(l.title_label_left);
    value
}

fn all(lines: &Lines, ids: &[Id]) -> Vec<Value> {
    lines.view(ids).into_iter().map(line).collect()
}

fn script(s: &scripts::ScriptLine) -> Value {
    let parts: Vec<Value> = (s.scripts.iter())
        .map(|s| json!([s.start, s.end, s.is_raised, s.bbox, s.body_count, s.is_in_formula]))
        .collect();
    json!({"bbox": s.bbox, "text": s.text, "source": s.source, "angle": s.angle, "scripts": parts})
}

pub fn lines(path: &str) -> Vec<Value> {
    let sources = match tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let page = |mut source: native::source::Source| {
        let (size, images) = (source.size, source.images.clone());
        let lines = &mut source.lines;
        let joined = merging::join_all(lines, &source.ids, size, &images);
        let seams = merging::script_seams(&lines.view(&joined), size);
        let seams: Vec<Value> =
            seams.iter().map(|s| json!([s.left.0, s.left.1, s.right.0, s.right.1, line(&s.line)])).collect();
        let chars: Vec<&native::model::Char> = source.chars.iter().map(|c| &**c).collect();
        let found = scripts::find(&lines.view(&joined), &chars, &source.rules, size);
        let mut page = json!({
            "file": path, "page": source.index, "joined": all(lines, &joined),
            "scripts": found.iter().map(script).collect::<Vec<_>>(), "seams": seams,
        });
        let restored = merging::restore_rows(lines, &joined, size, &images);
        page["restored"] = json!(all(lines, &restored));
        let restored = merging::join_rows(lines, &restored, size, &images);
        for (n, id) in restored.iter().enumerate() {
            let line = &mut lines[*id];
            let is_short = n % 3 == 0 && pyext::len(&line.text) <= 12;
            if line.kind.is_none() && (line.weight.unwrap_or(0.0) >= 600.0 || is_short) {
                line.kind = Some(Kind::ParagraphTitle);
            }
        }
        page["titles"] = json!(restored.iter().map(|id| lines[*id].kind.map(Kind::name)).collect::<Vec<_>>());
        merging::demote_run_ins(lines, &restored, size);
        page["demoted"] = json!(all(lines, &restored));
        let rows = merging::join_metrics(lines, &restored, size);
        let rows = merging::join_title_rows(lines, &rows, size);
        page["rows"] = json!(all(lines, &rows));
        let plain = merging::join_plain(lines, &rows, size, &images);
        page["plain"] = json!(all(lines, &plain));
        page
    };
    sources.into_iter().map(page).collect()
}
