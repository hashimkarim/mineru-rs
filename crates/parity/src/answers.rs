//! Gives the answers that the large model gave to Python: see
//! `parity/answers.py`.

use std::path::PathBuf;

use serde_json::Value;
use sha2::{Digest, Sha256};
use vlm::{Engine, Reader, Request, Result, Task};

struct Answers {
    folder: PathBuf,
}

/// Fails if the reference asked in another way.
fn check(task: Task, sampling: &Value) -> Result<()> {
    let [presence, frequency] = task.penalties();
    let expected = [
        ("temperature", Some(0.0)),
        ("top_p", Some(0.01)),
        ("top_k", Some(1.0)),
        ("repeat_penalty", Some(1.0)),
        ("no_repeat_ngram_size", Some(100.0)),
        ("presence_penalty", Some(presence)),
        ("frequency_penalty", Some(frequency)),
        ("repeat_last_n", task.window().map(f64::from)),
        ("n_predict", None),
    ];
    for (name, value) in expected {
        if sampling[name].as_f64() != value {
            return Err(format!("{name} is {} for {task:?}, not {value:?}", sampling[name]).into());
        }
    }
    Ok(())
}

impl Answers {
    fn answer(&self, Request { task, image }: &Request) -> Result<String> {
        let mut pixels = Sha256::new();
        pixels.update(format!("{}x{}\n", image.w, image.h));
        pixels.update(image.data.as_flattened());
        let key = crate::hex(&pixels.finalize());
        let key = crate::hex(&Sha256::digest(format!("{}\n{key}", task.prompt())));
        let path = self.folder.join(&key[..2]).join(format!("{key}.json"));
        let text = std::fs::read(&path).map_err(|_| {
            if let Some(folder) = std::env::var_os("MINERU_RS_ASKED") {
                let _ = image::save(folder.as_ref(), &key, image);
            }
            format!("Python did not ask {task:?} for {}x{}: {key}", image.w, image.h)
        })?;
        let known: Value = serde_json::from_slice(&text)?;
        check(*task, &known["sampling"])?;
        let error = || known["error"].as_str().unwrap_or("no answer");
        known["answer"].as_str().map(String::from).ok_or_else(|| error().into())
    }
}

mod image {
    use std::path::Path;

    /// Keeps a picture that Python did not ask about, for looking at it.
    pub fn save(folder: &Path, name: &str, image: &imgops::Rgb) -> std::io::Result<()> {
        let mut data = format!("P6 {} {} 255\n", image.w, image.h).into_bytes();
        data.extend(image.data.as_flattened());
        std::fs::write(folder.join(format!("{name}.ppm")), data)
    }
}

impl Engine for Answers {
    fn answer(&self, requests: Vec<Request>) -> Result<Vec<String>> {
        requests.iter().map(|request| self.answer(request)).collect()
    }
}

pub fn reader() -> Reader {
    let data = std::env::var_os("MINERU_RS_DATA").expect("MINERU_RS_DATA is set");
    let mut reader = Reader::new(Box::new(Answers { folder: PathBuf::from(data).join("answers") }));
    reader.writes_codes = false;
    reader
}
