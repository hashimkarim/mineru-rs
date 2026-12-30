//! Stage `paddleocr_vl`: the steps of the tier `paddleocr-vl` with the numbers
//! and answers that its two models gave to Python. With `OWN=1` the layout
//! model runs here. See `parity/paddleocr_vl.py`.

use std::path::PathBuf;

use blocks::document::Tier;
use imgops::Rgb;
use mineru::pdf::Options;
use pdfdoc::Document;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use vision::layout::Answer;
use vision::layout::paddle::{Region, regions, without_overlaps};
use vlm::{Request, Task};

fn kept(folder: &str, key: &str) -> Result<Value, String> {
    let data = PathBuf::from(std::env::var_os("MINERU_RS_DATA").expect("MINERU_RS_DATA is set"));
    let path = data.join("paddle").join(folder).join(&key[..2]).join(format!("{key}.json"));
    let text = std::fs::read(&path).map_err(|_| format!("Python has no {folder}/{key}"))?;
    serde_json::from_slice(&text).map_err(|e| e.to_string())
}

fn digest(image: &Rgb) -> String {
    let mut pixels = Sha256::new();
    pixels.update(format!("{}x{}\n", image.w, image.h));
    pixels.update(image.data.as_flattened());
    crate::hex(&pixels.finalize())
}

fn numbers(value: &Value) -> Vec<f32> {
    match value {
        Value::Array(values) => values.iter().flat_map(numbers).collect(),
        value => vec![value.as_f64().expect("a number") as f32],
    }
}

/// What the layout model said to Python. It only kept how the candidates that
/// may count stand to each other.
fn said(drawn: &str) -> Result<Answer, String> {
    let kept = kept("raw", drawn)?;
    let whole = |name: &str| -> Vec<i64> { serde_json::from_value(kept[name].clone()).expect("whole numbers") };
    let (n, asked) = (kept["count"].as_u64().expect("a count") as usize, whole("asked"));
    let among = |name: &str| {
        let mut out = vec![0f32; n * n];
        for (at, value) in numbers(&kept[name]).into_iter().enumerate() {
            out[asked[at / asked.len()] as usize * n + asked[at % asked.len()] as usize] = value;
        }
        out
    };
    let rows = numbers(&kept["rows"]);
    Answer::new(&rows, &whole("queries"), among("relative"), among("successor"), n).map_err(|e| e.to_string())
}

fn region(Region { label, score, bbox, quad }: &Region) -> Value {
    json!({"label": label.name(), "score": f64::from(*score), "box": bbox, "quad": quad})
}

/// The answer that Python got, if it asked in the same way.
fn answer(request: &Request) -> Result<String, String> {
    let prompt = request.task.prompt();
    let key = crate::hex(&Sha256::digest(format!("{prompt}\n{}", digest(&request.image))));
    let known = kept("answers", &key)?;
    let sampling = &known["sampling"];
    if sampling["temperature"] != 0 || sampling["max_tokens"] != vlm::PADDLE_TOKENS || sampling["top_p"] != Value::Null
    {
        return Err(format!("Python asked with {sampling}"));
    }
    Ok(known["answer"].as_str().unwrap_or_default().into())
}

pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let model = std::env::var_os("OWN").map(|_| crate::layout::model());
    let most = std::env::var("PAGES").map_or(usize::MAX, |n| n.parse().expect("a number of pages"));
    let (mut lines, mut texts) = (Vec::new(), Vec::new());
    for index in 0..document.page_count().min(most) {
        let mut line = |step: &str, value: Value| {
            lines.push(json!({"file": path, "page": index, "step": step, "value": value}));
        };
        let (image, _) = document.draw(index, paddle::DRAWING).expect("a page that can be drawn");
        let drawn = digest(&image);
        line("drawn", json!({"size": [image.w, image.h], "digest": drawn}));
        let found = if paddle::is_blank(&image) {
            Ok(Vec::new())
        } else {
            let answer = match &model {
                Some(model) => model.read_for_paddle(&image).map_err(|e| e.to_string()),
                None => said(&drawn),
            };
            answer.map(|answer| regions(&answer, image.w, image.h))
        };
        let found = match found {
            Ok(found) => found,
            Err(e) => {
                line("regions", json!({"error": e}));
                continue;
            }
        };
        line("regions", found.iter().map(region).collect());
        line("kept", without_overlaps(&found).iter().map(region).collect());
        let mut page = paddle::Page::new(&image, &found);
        let block = |b: &paddle::Block| json!({"label": b.label.name(), "box": b.bbox, "group": b.group, "image": b.image.as_ref().map(digest)});
        line("blocks", page.blocks.iter().map(block).collect());
        let questions = page.questions();
        let question =
            |q: &Request| json!({"prompt": q.task.prompt(), "size": [q.image.w, q.image.h], "image": digest(&q.image)});
        // Python asks about tables at the same time as about the rest.
        let (tables, rest): (Vec<_>, Vec<_>) = questions.iter().partition(|q| q.task == Task::PaddleTable);
        line("questions", rest.into_iter().chain(tables).map(question).collect());
        let answers: Result<Vec<String>, String> = questions.iter().map(answer).collect();
        match answers {
            Ok(answers) => page.answer(answers),
            Err(e) => {
                line("read", json!({"error": e}));
                continue;
            }
        }
        let block = |b: &paddle::Block| json!({"label": b.label.name(), "box": b.bbox, "content": b.content, "image": b.picture});
        line("read", page.blocks.iter().map(block).collect());
        let written = page.finish();
        let pictures: Map<String, Value> =
            written.pictures.iter().map(|(name, image)| (name.clone(), digest(image).into())).collect();
        line("pictures", pictures.into());
        texts.push(written.markdown);
    }
    lines.push(json!({"file": path, "markdown": texts.join("\n\n")}));
    lines
}

/// Gives the answers of the reading model.
struct Kept;

impl vlm::Engine for Kept {
    fn answer(&self, requests: Vec<Request>) -> vlm::Result<Vec<String>> {
        requests.iter().map(|request| Ok(answer(request)?)).collect()
    }
}

/// What the program writes for a file: the plain Markdown, and each file in the
/// archive.
pub fn archive(path: &str) -> Vec<Value> {
    let find = |page: &Rgb| Ok(said(&digest(page))?);
    let models = crate::models().with_paddle(Box::new(find), Box::new(Kept));
    let data = std::fs::read(path).expect("a readable file");
    let options = Options { long_pages: None, ..Options::new(Tier::PaddleOcrVl) };
    let document = match mineru::pdf::convert(data.into(), &models, &options) {
        Ok(document) => document,
        Err(e) => return vec![json!({"file": path, "error": e.to_string()})],
    };
    let delimiters = Default::default();
    let mut lines = vec![json!({"file": path, "markdown": render::output::markdown(&document, &delimiters)})];
    let archive = render::output::zip(document, &delimiters).expect("an archive");
    let line = |(name, content)| json!({"file": path, "name": name, "content": content});
    lines.extend(crate::finals::entries(archive).into_iter().map(line));
    lines
}
