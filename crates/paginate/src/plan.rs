//! Where a picture is divided, and the record of it that goes into results.

use docvortex_core::image_partition::plan_rgb_with_guards;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::folds;
use crate::{Error, Result};

/// The most pixels that are decoded at once.
pub const MOST_IN_MEMORY: usize = 80_000_000;

/// A range of rows, without its end.
pub type Rows = [usize; 2];

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// Height by width of the pages to aim for.
    pub target_ratio: f64,
    pub dpi: f64,
    pub max_source_pixels: usize,
    pub max_analysis_pixels: usize,
    pub max_candidates: usize,
    pub max_search_edges: usize,
    pub max_pages: usize,
    pub max_page_height: Option<usize>,
    /// Whether a JPEG file is never put into the PDF as it is.
    pub is_lossless: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            target_ratio: std::f64::consts::SQRT_2,
            dpi: 200.0,
            max_source_pixels: 320_000_000,
            max_analysis_pixels: 8_000_000,
            max_candidates: 20_000,
            max_search_edges: 2_000_000,
            max_pages: 1000,
            max_page_height: Some(3400),
            is_lossless: false,
        }
    }
}

impl Options {
    pub fn is_long(&self, width: f64, height: f64) -> bool {
        height / width > self.target_ratio * 1.5
    }

    /// For a picture on which a page is planned: with `scale` pixels per
    /// point, where the page itself will get `output` of them.
    pub fn at_scale(&self, scale: f64, output: f64) -> Self {
        let height = |most: usize| ((most as f64 * (scale / output)).floor() as usize).max(1);
        Self { dpi: scale * 72.0, max_page_height: self.max_page_height.map(height), ..self.clone() }
    }

    /// Reads what `to_json` wrote.
    pub fn from_json(options: &Value) -> Option<Self> {
        let count = |key: &str| options.get(key)?.as_u64().map(|count| count as usize);
        Some(Self {
            target_ratio: options.get("target_aspect_ratio")?.as_f64()?,
            dpi: options.get("dpi")?.as_f64()?,
            max_source_pixels: count("max_source_pixels")?,
            max_analysis_pixels: count("max_analysis_pixels")?,
            max_candidates: count("max_candidates")?,
            max_search_edges: count("max_search_edges")?,
            max_pages: count("max_pages")?,
            max_page_height: count("max_page_height_px"),
            is_lossless: options.get("encoding")? == "lossless",
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "dpi": self.dpi,
            "encoding": if self.is_lossless { "lossless" } else { "auto" },
            "max_analysis_pixels": self.max_analysis_pixels,
            "max_candidates": self.max_candidates,
            "max_page_height_px": self.max_page_height,
            "max_pages": self.max_pages,
            "max_search_edges": self.max_search_edges,
            "max_source_pixels": self.max_source_pixels,
            "mode": "auto",
            "target_aspect_ratio": self.target_ratio,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    NotNeeded,
    Partitioned,
    /// Some pages are higher than they should be.
    WithTallRegions,
    NoSafePartition,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::NotNeeded => "not_needed",
            Status::Partitioned => "partitioned",
            Status::WithTallRegions => "partitioned_with_tall_regions",
            Status::NoSafePartition => "no_safe_partition",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Encoding {
    /// Compressed without loss.
    Flate,
    /// The JPEG file itself.
    Jpeg,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub code: &'static str,
    pub message: String,
    pub rows: Option<Rows>,
}

impl Note {
    pub fn new(code: &'static str, message: impl Into<String>, rows: Option<Rows>) -> Self {
        Self { code, message: message.into(), rows }
    }
}

/// How a picture is divided.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub source_sha256: String,
    /// That of the pixels.
    pub pixels_sha256: String,
    pub profile_sha256: Option<String>,
    pub width: usize,
    pub height: usize,
    /// From 0 to the height, or the width of a picture with folds.
    pub cuts: Vec<usize>,
    pub options: Options,
    pub status: Status,
    pub notes: Vec<Note>,
    /// Pillow's mode of the file.
    pub source_mode: &'static str,
    pub orientation: u8,
    pub has_folds: bool,
    pub algorithm: &'static str,
    pub encoding: Encoding,
}

impl Plan {
    pub fn page_count(&self) -> usize {
        self.cuts.len() - 1
    }

    /// With its keys in alphabetical order.
    pub fn to_json(&self) -> Value {
        let mut out = serde_json::Map::new();
        let mut put = |key: &str, value: Value| out.insert(key.into(), value);
        put("algorithm_version", json!(self.algorithm));
        if self.has_folds {
            put("axis", json!("x"));
        }
        put("cuts", json!(self.cuts));
        let note = |n: &Note| json!({"code": n.code, "message": n.message, "source_y_range": n.rows});
        put("diagnostics", self.notes.iter().map(note).collect());
        put("height_px", json!(self.height));
        if let Some(digest) = &self.profile_sha256 {
            put("normalized_icc_sha256", json!(digest));
        }
        put("normalized_sha256", json!(self.pixels_sha256));
        put("options", self.options.to_json());
        put("pixel_encoding", json!(if self.encoding == Encoding::Jpeg { "passthrough_jpeg" } else { "flate_rgb" }));
        put("schema_version", json!(if self.has_folds { 2 } else { 1 }));
        put("source_mode", json!(self.source_mode));
        put("source_orientation", json!(self.orientation));
        put("source_sha256", json!(self.source_sha256));
        put("status", json!(self.status.name()));
        put("width_px", json!(self.width));
        Value::Object(out)
    }
}

pub fn sha256(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

pub fn hex(digest: &[u8]) -> String {
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// What the search for places to cut came to.
#[derive(Clone, Debug, Default)]
pub struct Summary {
    pub analysis: [usize; 2],
    pub components: usize,
    pub candidates: usize,
    pub rejected: usize,
    pub edges: usize,
}

/// Rows that a plan has to say something about.
#[derive(Clone, Debug, Default)]
pub struct Regions {
    pub tall: Vec<Rows>,
    pub short: Vec<Rows>,
    pub tables: Vec<Rows>,
    pub soft: Vec<Rows>,
}

/// What a plan says about itself. The texts are the reference's, as they are
/// part of the results.
pub fn describe(cuts: &[usize], summary: &Summary, regions: &Regions) -> (Status, Vec<Note>) {
    let is_whole = cuts.len() == 2;
    let status = match is_whole {
        true => Status::NoSafePartition,
        false if !regions.tall.is_empty() => Status::WithTallRegions,
        false => Status::Partitioned,
    };
    let Summary { analysis: [width, height], components, candidates, rejected, edges } = summary;
    let text = format!(
        "{{\"analysis_height\": {height}, \"analysis_width\": {width}, \"components\": {components}, \
         \"rejected_candidates\": {rejected}, \"safe_candidates\": {candidates}, \"search_edges\": {edges}}}"
    );
    let mut notes = vec![Note::new("analysis_summary", text, None)];
    let groups = [
        ("tall_region", "保留无法在普通页高内安全分开的区域", &regions.tall),
        ("short_region", "安全边界限制形成较短页面，需检查内容关系", &regions.short),
        ("table_row_boundary", "在原图核验的完整表格横边界顶端分页；边界像素完整归下一页", &regions.tables),
        ("soft_split_in_tall_block", "超高区域内部按低纹理横向留白带执行二级安全切分", &regions.soft),
    ];
    for (code, message, rows) in groups {
        notes.extend(rows.iter().map(|rows| Note::new(code, message, Some(*rows))));
    }
    if is_whole {
        notes.push(Note::new("no_safe_partition", "未找到能够完整覆盖源图的多页安全方案", None));
    }
    (status, notes)
}

/// Rows that must not be cut.
#[derive(Clone, Copy, Debug, Default)]
pub struct Protected<'a> {
    pub always: &'a [Rows],
    /// In the first search only.
    pub first: &'a [Rows],
}

/// Runs DocVortex's search on pixels.
pub fn search(
    rgb: &[u8],
    [width, height]: [usize; 2],
    options: &Options,
    protected: Protected,
) -> Result<(Vec<usize>, Summary, Regions)> {
    let plan = plan_rgb_with_guards(
        rgb,
        width,
        height,
        options.target_ratio,
        options.max_analysis_pixels,
        options.max_candidates,
        options.max_search_edges,
        options.max_pages,
        protected.always,
        options.max_page_height,
        (protected.first, &[]),
    )
    .map_err(|e| if e.starts_with("resource_limit") { Error::Limit(e) } else { Error::Invalid(e) })?;
    let summary = Summary {
        analysis: plan.analysis_size,
        components: plan.component_count,
        candidates: plan.candidate_count,
        rejected: plan.rejected_count,
        edges: plan.evaluated_edges,
    };
    let regions = Regions {
        tall: plan.tall_regions,
        short: plan.short_regions,
        tables: plan.table_boundaries,
        soft: plan.soft_boundaries,
    };
    Ok((plan.cuts, summary, regions))
}

/// A picture to divide, and what the plan says about where it is from.
pub struct Source<'a> {
    pub rgb: &'a [u8],
    pub size: [usize; 2],
    /// Its size before it was made smaller, upright.
    pub original_size: [usize; 2],
    pub sha256: String,
    pub mode: &'static str,
    pub orientation: u8,
    pub profile: Option<&'a [u8]>,
    /// Whether the PDF can hold the file itself.
    pub is_plain_jpeg: bool,
    pub can_have_folds: bool,
}

pub fn plan(source: Source, options: &Options, protected: Protected, algorithm: &'static str) -> Result<Plan> {
    let [width, height] = source.size;
    let [full_width, full_height] = source.original_size;
    let mut out = Plan {
        source_sha256: source.sha256,
        pixels_sha256: sha256(source.rgb),
        profile_sha256: source.profile.map(sha256),
        width,
        height,
        cuts: vec![0, height],
        options: options.clone(),
        status: Status::NotNeeded,
        notes: Vec::new(),
        source_mode: source.mode,
        orientation: source.orientation,
        has_folds: false,
        algorithm,
        encoding: Encoding::Flate,
    };
    if options.is_long(full_width as f64, full_height as f64) {
        let (cuts, summary, regions) = search(source.rgb, source.size, options, protected)?;
        (out.status, out.notes) = describe(&cuts, &summary, &regions);
        out.cuts = cuts;
    } else if width > height {
        let is_wide = source.can_have_folds && full_width as f64 >= 1.8 * full_height as f64 && height >= 300;
        if is_wide && let Some(cuts) = folds::find(source.rgb, source.size, options) {
            out.cuts = cuts;
            out.has_folds = true;
            out.status = Status::Partitioned;
            out.algorithm = "image-folds-v1";
            out.notes.push(Note::new("wide_folds", "按重复竖向分隔从左至右拆分独立折面", None));
        } else if options.max_page_height.is_some_and(|most| width > most) {
            let text = "超宽横图不在纵向分页范围内，保持单页";
            out.notes.push(Note::new("wide_aspect_not_paginated", text, None));
        }
    }
    if !protected.always.is_empty() {
        let text = format!("保护 {} 个原生纵向区间", protected.always.len());
        out.notes.push(Note::new("native_protection", text, None));
    }
    if out.status == Status::NotNeeded && source.is_plain_jpeg {
        out.encoding = Encoding::Jpeg;
    }
    Ok(out)
}
