//! Results that another parse server made.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Whether a file is what was asked for.
pub fn check(path: &Path, formats: &[String]) -> Result<(), String> {
    let is_only = |format: &str| formats == [format];
    if !is_only("html") {
        let names = client::check_archive(path)?;
        let is_whole = !is_only("docx") || names.iter().any(|name| name == "word/document.xml");
        return if is_whole { Ok(()) } else { Err("no Word document".into()) };
    }
    let mut start = Vec::new();
    let file = File::open(path).map_err(|e| e.to_string())?;
    file.take(1 << 18).read_to_end(&mut start).map_err(|e| e.to_string())?;
    let is_page = String::from_utf8_lossy(&start).to_lowercase().contains("<html");
    if is_page { Ok(()) } else { Err("no HTML document".into()) }
}

/// What the result for a file is called.
pub fn name(file: &str, formats: &[String]) -> String {
    let (stem, _) = mineru::input::split_name(file.as_ref());
    match formats {
        [only] if only == "docx" || only == "html" => format!("{stem}.{only}"),
        _ => format!("{stem}.zip"),
    }
}
