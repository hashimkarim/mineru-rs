//! The pictures of a book: the port of `epub/assets.py`.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use blocks::block::{Image, Picture};
use pictures::Pixels;
use pyext::url::Url;
use sha2::{Digest, Sha256};

use crate::files::Files;

/// Collects pictures under names made from what is in them.
pub struct Pictures<'a> {
    files: Option<&'a Files>,
    /// The names of those that were asked for by their paths.
    known: HashMap<String, Option<String>>,
    /// The name, the MIME type and the data.
    pub all: BTreeMap<String, (&'static str, Arc<[u8]>)>,
}

impl<'a> Pictures<'a> {
    pub fn new(files: Option<&'a Files>) -> Self {
        Self { files, known: HashMap::new(), all: BTreeMap::new() }
    }

    /// The address of the picture of a block.
    pub fn of_block(&mut self, image: &Image) -> Option<String> {
        let path = image.path.as_deref().filter(|path| !path.is_empty());
        path.and_then(|path| self.file(path)).or_else(|| self.add_picture(image.inline.as_ref()?))
    }

    /// The new address for one in HTML.
    pub fn at(&mut self, address: &str) -> Option<String> {
        let address = pyext::strip(address);
        if address.to_lowercase().starts_with("data:") {
            return self.add_picture(&media::read_uri(address)?);
        }
        let url = Url::split(address).filter(|_| !address.starts_with(['/', '\\']))?;
        let is_path = [&url.scheme, &url.place, &url.query, &url.fragment].iter().all(|part| part.is_empty());
        if !is_path { None } else { self.file(&pyext::unquote(&url.path)) }
    }

    fn file(&mut self, path: &str) -> Option<String> {
        if let Some(name) = self.known.get(path) {
            return name.clone();
        }
        let data = self.files.filter(|_| blocks::read::is_safe_path(path)).and_then(|files| files.get(path));
        let name = data.cloned().and_then(|data| {
            let name = path.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
            let format = name.rsplit_once('.').filter(|(stem, format)| !stem.is_empty() && !format.is_empty());
            self.add(data, format.map(|(_, format)| format))
        });
        self.known.insert(path.into(), name.clone());
        name
    }

    fn add_picture(&mut self, picture: &Picture) -> Option<String> {
        self.add(picture.data.clone(), Some(&picture.format))
    }

    fn add(&mut self, data: Arc<[u8]>, declared: Option<&str>) -> Option<String> {
        let (data, format) = prepare(data, declared.map(media::extension).as_deref())?;
        let digest: String = Sha256::digest(&data).iter().map(|byte| format!("{byte:02x}")).collect();
        let name = format!("{digest}.{format}");
        let kind = match format {
            "jpg" => "image/jpeg",
            "gif" => "image/gif",
            _ => "image/png",
        };
        let address = format!("../assets/{name}");
        self.all.entry(name).or_insert((kind, data));
        Some(address)
    }
}

/// The picture in a format that every reader of books knows.
fn prepare(data: Arc<[u8]>, declared: Option<&str>) -> Option<(Arc<[u8]>, &'static str)> {
    if declared == Some("svg") || media::looks_like_svg(&data) {
        let (png, _, _) = media::generated_png(&data).filter(|_| declared.is_none_or(|name| name == "svg"))?;
        return prepare(png.into(), Some("png"));
    }
    let format = media::extension(pictures::format(&data)?);
    let picture = pictures::open(&data).ok().filter(|_| declared.is_none_or(|declared| declared == format))?;
    if let Some(format) = ["gif", "jpg", "png"].into_iter().find(|own| *own == format) {
        return media::is_size_allowed(picture.size()).then_some((data, format));
    }
    let picture = match picture.pixels {
        Pixels::Rgba(_) => picture,
        Pixels::GrayAlpha(image) => {
            let data = image.data.iter().map(|[v, a]| [*v, *v, *v, *a]).collect();
            let image = imgops::Image { w: image.w, h: image.h, data };
            pictures::Picture { pixels: Pixels::Rgba(image), frames: 1 }
        }
        pixels => pictures::Picture { pixels: Pixels::Rgb(pixels.to_rgb()), frames: 1 },
    };
    let png = media::is_size_allowed(picture.size()).then(|| media::encode_png(&picture))?;
    Some((png.ok()?.into(), "png"))
}
