//! Lines cut out by outlines; the file has an image size and outlines in each
//! line.

use imgops::Rgb;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use vision::bent;

fn image(w: usize, h: usize) -> Rgb {
    let pixel = |x: usize, y: usize| [x * 7 + y * 13, x * y / 5, x * x / 9 + y * 3].map(|v| (v % 256) as u8);
    Rgb::from_vec(w, h, (0..h).flat_map(|y| (0..w).map(move |x| pixel(x, y))).collect())
}

fn told(cut: &Rgb) -> Value {
    let sum: String = Sha256::digest(cut.data.as_flattened()).iter().take(8).map(|b| format!("{b:02x}")).collect();
    json!([cut.w, cut.h, sum])
}

pub fn lines(path: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a readable file");
    let line = |line: &str| {
        let (w, h, outlines): (usize, usize, Vec<Vec<[i32; 2]>>) = serde_json::from_str(line).expect("outlines");
        let image = image(w, h);
        let outlines: Vec<_> = bent::order(&outlines).into_iter().map(|at| outlines[at].clone()).collect();
        let crops: Vec<Value> =
            outlines.iter().map(|o| bent::cut(&image, o).map_or(Value::Null, |c| told(&c))).collect();
        json!({"outlines": outlines, "crops": crops})
    };
    text.lines().map(line).collect()
}
