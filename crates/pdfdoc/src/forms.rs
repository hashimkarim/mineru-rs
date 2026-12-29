//! The forms (reusable drawings) on a page: what each instance holds and how
//! the file declares it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use pdfium::{PAGEOBJ_FORM, PAGEOBJ_IMAGE, PAGEOBJ_PATH, PAGEOBJ_TEXT, Page, TextPage};
use pdfobj::{Dict, File, Id, Object, Operation};

use crate::geom::{self, BBox, Frame, IDENTITY, Matrix};
use crate::objects::{self, Extents, MAX_DEPTH, Raw};
use crate::paths;

#[derive(Clone, Debug, PartialEq)]
pub struct FormInfo {
    pub parent: Option<usize>,
    /// Its number among the forms of each container on the way to it.
    pub occurrence: Vec<usize>,
    pub bbox: BBox,
    pub declared_bbox: Option<BBox>,
    pub media_bbox: BBox,
    pub matrix: Matrix,
    pub clip: Option<BBox>,
    pub paint_order: usize,
    /// Characters of the text page.
    pub characters: BTreeSet<usize>,
    pub paths: BTreeSet<usize>,
    pub images: Vec<(BBox, Option<usize>)>,
    /// The file declares the same tree of forms with the same matrices.
    pub structure_valid: bool,
    pub parallel_rules_only: bool,
    pub declared_watermark: bool,
    /// Holds something that is neither text, path nor image.
    pub has_untracked: bool,
}

struct Declaration {
    bbox: BBox,
    matrix: Matrix,
    watermark: bool,
}

enum Step {
    Push,
    Pop,
    Turn(Matrix),
    Draw(Vec<u8>),
}

/// The changes of the matrix and the drawn objects of a content stream.
fn steps(data: &[u8]) -> Option<Vec<Step>> {
    if let Some(program) = docvortex_core::form_events::form_state_program(data) {
        return program
            .into_iter()
            .map(|(kind, values, name)| {
                Some(match kind {
                    0 => Step::Push,
                    1 => Step::Pop,
                    2 => Step::Turn(values.try_into().ok()?),
                    _ => {
                        let (from, to) = name?;
                        let mut lexer = pdfobj::Lexer::new(&data[from..to], 0);
                        Step::Draw(lexer.object()?.name()?.to_vec())
                    }
                })
            })
            .collect();
    }
    let mut steps = Vec::new();
    for Operation { operator, operands } in &pdfobj::operators(data)? {
        steps.push(match *operator {
            b"q" => Step::Push,
            b"Q" => Step::Pop,
            b"cm" => {
                let values: Option<Vec<f64>> = operands.iter().map(Object::number).collect();
                Step::Turn(values?.try_into().ok()?)
            }
            b"Do" => Step::Draw(operands.first()?.name()?.to_vec()),
            _ => continue,
        });
    }
    Some(steps)
}

/// The names of the objects that a content stream draws.
pub(crate) fn drawn(data: &[u8]) -> Vec<Vec<u8>> {
    if let Some(steps) = steps(data) {
        let name = |step| if let Step::Draw(name) = step { Some(name) } else { None };
        return steps.into_iter().filter_map(name).collect();
    }
    let mut names = Vec::new();
    pdfobj::operations(data, |operator, operands| {
        if operator == b"Do" {
            names.extend(operands.first().and_then(Object::name).map(<[u8]>::to_vec));
        }
    });
    names
}

struct Declared<'a> {
    file: &'a File,
    found: BTreeMap<Vec<usize>, Declaration>,
    programs: HashMap<Id, std::rc::Rc<Vec<Step>>>,
}

impl Declared<'_> {
    fn watermark(&self, form: &Dict) -> bool {
        let kind = self.file.get_dict(form, "PieceInfo").and_then(|p| self.file.get_dict(&p, "ADBE_CompoundType"));
        kind.and_then(|k| k.raw("Private").cloned()).is_some_and(|p| p.is_name("Watermark"))
    }

    fn walk(&mut self, steps: &[Step], resources: &Dict, matrix: Matrix, at: &[usize], active: &[Id]) -> Option<()> {
        let mut matrix = matrix;
        let mut stack = Vec::new();
        let mut index = 0;
        for step in steps {
            let name = match step {
                Step::Push => {
                    stack.push(matrix);
                    continue;
                }
                Step::Pop => {
                    matrix = stack.pop()?;
                    continue;
                }
                Step::Turn(turn) => {
                    matrix = geom::multiply(turn, &matrix);
                    continue;
                }
                Step::Draw(name) => name,
            };
            let objects = self.file.get_dict(resources, "XObject")?;
            let reference = objects.0.iter().find(|(k, _)| k == name).map(|(_, v)| v)?;
            let object = self.file.resolve(reference);
            let stream = object.stream()?;
            if !self.file.get(&stream.dict, "Subtype").is_some_and(|s| s.is_name("Form")) {
                continue;
            }
            let mut path = at.to_vec();
            path.push(index);
            index += 1;
            let Object::Ref(id) = reference else { return None };
            if active.contains(id) {
                return None;
            }
            let own: Matrix = match self.file.numbers(&stream.dict, "Matrix") {
                Some(values) => values.try_into().ok()?,
                None => IDENTITY,
            };
            let combined = geom::multiply(&own, &matrix);
            let bbox: BBox = self.file.numbers(&stream.dict, "BBox")?.try_into().ok()?;
            if !bbox.iter().chain(&combined).all(|v| v.is_finite()) {
                return None;
            }
            let watermark = self.watermark(&stream.dict);
            self.found.insert(path.clone(), Declaration { bbox, matrix: combined, watermark });
            if path.len() >= MAX_DEPTH {
                continue;
            }
            let program = match self.programs.get(id) {
                Some(program) => program.clone(),
                None => {
                    let program = std::rc::Rc::new(self::steps(&self.file.decode(stream)?)?);
                    self.programs.insert(*id, program.clone());
                    program
                }
            };
            let inner = self.file.get_dict(&stream.dict, "Resources");
            let mut active = active.to_vec();
            active.push(*id);
            self.walk(&program, inner.as_ref().unwrap_or(resources), combined, &path, &active)?;
        }
        Some(())
    }
}

/// Every form instance that the page's content declares; `None` if the
/// content is damaged.
fn declarations(file: &File, page: &Dict) -> Option<BTreeMap<Vec<usize>, Declaration>> {
    let mut declared = Declared { file, found: BTreeMap::new(), programs: HashMap::new() };
    if file.get(page, "Contents").is_some_and(|c| c != Object::Null) {
        let program = steps(&file.content(page)?)?;
        let resources = file.get_dict(page, "Resources").unwrap_or_default();
        declared.walk(&program, &resources, IDENTITY, &[], &[])?;
    }
    Some(declared.found)
}

/// Lines of the same length at regular distances, as in a grid's rows.
fn is_parallel_rules(page: &Page, raw: Raw, matrix: &Matrix) -> bool {
    let fns = page.fns();
    let (mut fill, mut stroke, mut width) = (0, 0, 0f32);
    // SAFETY: the path belongs to a page that is open. A segment that it does not have
    // gives null.
    let drawn = unsafe {
        (fns.FPDFPath_CountSegments)(raw) >= 8
            && (fns.FPDFPath_GetDrawMode)(raw, &mut fill, &mut stroke) != 0
            && fill == 0
            && stroke != 0
            && (fns.FPDFPageObj_GetStrokeWidth)(raw, &mut width) != 0
    };
    let Some(parts) = drawn.then(|| paths::subpaths(fns, raw)).flatten() else { return false };
    if parts.len() < 4 || parts.iter().any(|p| p.closed || p.points.len() != 2 || p.lines.len() != 1) {
        return false;
    }
    let lines: Vec<[[f64; 2]; 2]> =
        parts.iter().map(|p| [p.points[0], p.points[1]].map(|q| geom::apply(q, matrix)).map(|(x, y)| [x, y])).collect();
    let stretch = pyext::hypot(matrix[0], matrix[1]).max(pyext::hypot(matrix[2], matrix[3]));
    let thickness = f64::from(width) * stretch;
    [0, 1].into_iter().any(|axis| {
        if lines.iter().any(|[a, b]| (a[axis] - b[axis]).abs() > 0.01) {
            return false;
        }
        let mut positions: Vec<f64> = lines.iter().map(|l| l[0][axis]).collect();
        positions.sort_by(f64::total_cmp);
        let along = |l: &[[f64; 2]; 2]| (l[0][1 - axis].min(l[1][1 - axis]), l[0][1 - axis].max(l[1][1 - axis]));
        let (from, to) = along(&lines[0]);
        let tolerance = 0.01 * (to - from);
        tolerance > 0.0
            && lines.iter().map(along).all(|(a, b)| (a - from).abs() <= tolerance && (b - to).abs() <= tolerance)
            && positions.windows(2).all(|p| p[1] - p[0] > f64::max(0.5, 4.0 * thickness))
    })
}

/// A form on the page holds this one and is at least four times as large.
fn is_grid_crop(bbox: BBox, roots: &[BBox]) -> bool {
    let holds = |r: &BBox| r[0] <= bbox[0] && r[1] <= bbox[1] && bbox[2] <= r[2] && bbox[3] <= r[3];
    geom::solid(bbox).is_some() && roots.iter().any(|r| geom::area(*r) >= 4.0 * geom::area(bbox) && holds(r))
}

struct Walk<'a> {
    page: &'a Page,
    frame: &'a Frame,
    extents: &'a mut Extents,
    forms: Vec<FormInfo>,
    /// The form that holds a text object.
    texts: HashMap<usize, usize>,
    rasters: HashMap<usize, usize>,
    /// Forms that hold nothing but one path.
    sole_paths: HashMap<usize, (Raw, Matrix)>,
    path_index: usize,
    paint_order: usize,
}

impl Walk<'_> {
    fn untracked(&mut self, ancestors: &[usize]) {
        ancestors.iter().for_each(|a| self.forms[*a].has_untracked = true);
    }

    fn container(&mut self, raw: Raw, parent: &Matrix, ancestors: &[usize], at: &[usize], clip: Option<BBox>) {
        if ancestors.len() >= MAX_DEPTH {
            return self.untracked(ancestors);
        }
        let page = self.page;
        let fns = page.fns();
        let in_form = !ancestors.is_empty();
        let count =
            // SAFETY: the page is open, and so are the forms on it. An index that they do not
            // have gives null.
            unsafe { if in_form { (fns.FPDFFormObj_CountObjects)(raw) } else { (fns.FPDFPage_CountObjects)(raw) } };
        let mut form_index = 0;
        for index in 0..count {
            // SAFETY: the page is open, and so are the forms on it. An index that they do not
            // have gives null.
            let object = unsafe {
                if in_form {
                    (fns.FPDFFormObj_GetObject)(raw, index as _)
                } else {
                    (fns.FPDFPage_GetObject)(raw, index)
                }
            };
            let Some(matrix) = objects::matrix(fns, object) else {
                self.untracked(ancestors);
                continue;
            };
            let combined = geom::multiply(&matrix, parent);
            let clip = objects::clip_bounds(fns, object, parent, clip);
            let paint_order = self.paint_order;
            self.paint_order += 1;
            // SAFETY: the object belongs to a page that is open.
            match unsafe { (fns.FPDFPageObj_GetType)(object) } {
                PAGEOBJ_FORM => {
                    let mut path = at.to_vec();
                    path.push(form_index);
                    form_index += 1;
                    let id = self.forms.len();
                    let bbox = self.form_bbox(object, parent, clip, in_form);
                    self.forms.push(FormInfo {
                        parent: ancestors.last().copied(),
                        occurrence: path.clone(),
                        bbox: bbox.unwrap_or([0.0; 4]),
                        declared_bbox: None,
                        media_bbox: [0.0; 4],
                        matrix: combined,
                        clip,
                        paint_order,
                        characters: BTreeSet::new(),
                        paths: BTreeSet::new(),
                        images: Vec::new(),
                        structure_valid: false,
                        parallel_rules_only: false,
                        declared_watermark: false,
                        has_untracked: false,
                    });
                    let mut inside = ancestors.to_vec();
                    inside.push(id);
                    self.container(object, &combined, &inside, &path, clip);
                }
                PAGEOBJ_TEXT => {
                    if let Some(owner) = ancestors.last() {
                        self.texts.insert(object as usize, *owner);
                    }
                }
                PAGEOBJ_PATH => {
                    if let ([form], 1) = (ancestors, count) {
                        self.sole_paths.insert(*form, (object, combined));
                    }
                    for ancestor in ancestors {
                        self.forms[*ancestor].paths.insert(self.path_index);
                    }
                    self.path_index += 1;
                }
                PAGEOBJ_IMAGE => {
                    let seen = objects::image_box(&combined, self.frame);
                    if let Some(bbox) = seen.and_then(|b| objects::clipped(b, clip, self.frame))
                        && in_form
                    {
                        let next = self.rasters.len();
                        let id = *self.rasters.entry(object as usize).or_insert(next);
                        for ancestor in ancestors {
                            self.forms[*ancestor].images.push((bbox, Some(id)));
                        }
                    }
                }
                _ => self.untracked(ancestors),
            }
        }
    }

    fn form_bbox(&mut self, raw: Raw, parent: &Matrix, clip: Option<BBox>, in_form: bool) -> Option<BBox> {
        let bounds = objects::object_bounds(self.page.fns(), raw).unwrap_or([0.0; 4]);
        let seen = geom::turned(bounds, |p| self.frame.point(geom::apply(p, parent)));
        let mut seen = objects::clipped(seen, clip, self.frame);
        if !in_form {
            let extent = objects::shared_extent(self.page, raw, self.frame, self.extents);
            if let (Some(bbox), Some(extent)) = (seen, extent) {
                seen = Some(geom::intersect(bbox, extent));
            }
        }
        seen.and_then(|b| self.frame.clamp(b))
    }
}

/// The number that `owners` gives each character's object.
pub(crate) fn character_owners(text: &TextPage, owners: HashMap<usize, usize>) -> Vec<Option<usize>> {
    let count = text.count_chars().unwrap_or(0);
    let getter = text.fns().FPDFText_GetTextObject as usize;
    // SAFETY: the addresses are those of PDFium's functions with the types that are
    // expected, and what they read is open.
    unsafe { docvortex_pdfium::read_char_form_owners(getter, text.raw() as usize, count, owners) }.unwrap_or_default()
}

/// All form instances in the order they are painted, and the numbers of the
/// images in them by address.
pub fn read(
    page: &Page,
    text: &TextPage,
    frame: &Frame,
    source: Option<(&File, &Dict)>,
    extents: &mut Extents,
) -> (Vec<FormInfo>, HashMap<usize, usize>) {
    let mut walk = Walk {
        page,
        frame,
        extents,
        forms: Vec::new(),
        texts: HashMap::new(),
        rasters: HashMap::new(),
        sole_paths: HashMap::new(),
        path_index: 0,
        paint_order: 0,
    };
    walk.container(page.raw(), &IDENTITY, &[], &[], None);
    let Walk { mut forms, texts, rasters, sole_paths, .. } = walk;
    if forms.is_empty() {
        return (forms, rasters);
    }
    for (index, owner) in character_owners(text, texts).into_iter().enumerate() {
        let mut owner = owner;
        while let Some(form) = owner {
            forms[form].characters.insert(index);
            owner = forms[form].parent;
        }
    }
    let mut media = [0.0, 0.0, f64::from(page.width()), f64::from(page.height())];
    let mut declared = BTreeMap::new();
    if let Some((file, dict)) = source
        && let Some(found) = declarations(file, dict)
        && let Some(numbers) = file.numbers(dict, "MediaBox")
        && let Ok(numbers) = BBox::try_from(numbers)
    {
        declared = found;
        media = frame.visual(numbers);
    }
    let same_tree = declared.len() == forms.len() && forms.iter().all(|f| declared.contains_key(&f.occurrence));
    let roots: Vec<BBox> = forms.iter().filter(|f| f.parent.is_none()).map(|f| f.bbox).collect();
    for id in 0..forms.len() {
        let close = |a: f64, b: f64| a == b || (a - b).abs() <= f64::max(1e-5 * a.abs().max(b.abs()), 1e-3);
        let parent_clip = forms[id].parent.and_then(|p| forms[p].clip);
        let form = &mut forms[id];
        form.media_bbox = media;
        let declaration = declared
            .get(&form.occurrence)
            .filter(|d| same_tree && form.matrix.iter().zip(&d.matrix).all(|(a, b)| close(*a, *b)));
        let Some(declaration) = declaration else { continue };
        let own = geom::turned(declaration.bbox, |p| frame.point(geom::apply(p, &declaration.matrix)));
        let mut visible = own;
        if let Some(clip) = form.clip {
            visible = geom::intersect(visible, frame.visual(clip));
        }
        // The parent's clip has become a box as it is seen by now.
        if let Some(clip) = parent_clip {
            visible = geom::intersect(visible, clip);
        }
        form.structure_valid = true;
        form.declared_bbox = Some(own);
        form.declared_watermark = declaration.watermark;
        form.clip = Some(visible);
        form.bbox = geom::intersect(form.bbox, visible);
        form.images = std::mem::take(&mut form.images)
            .into_iter()
            .filter_map(|(b, id)| geom::solid(geom::intersect(b, visible)).map(|b| (b, id)))
            .collect();
        form.parallel_rules_only = sole_paths
            .get(&id)
            .is_some_and(|(raw, matrix)| is_grid_crop(form.bbox, &roots) && is_parallel_rules(page, *raw, matrix));
    }
    (forms, rasters)
}
