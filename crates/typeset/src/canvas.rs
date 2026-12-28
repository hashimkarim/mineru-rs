//! Drawing on the pages of a PDF file.

use mathdraw::{Shape, Step};

use crate::font::{Font, escape};
use crate::number::{number, numbers};
use crate::pdf::{Document, Info, Page, Place, Target};
use crate::{Color, Formula, formula, image};

/// The state that `saved` keeps.
#[derive(Clone, Copy, Debug)]
struct State {
    font: Font,
    size: f64,
    leading: f64,
    matrix: [f64; 6],
    line_width: f64,
    /// Nothing before a colour was set.
    stroke: Option<Color>,
}

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

const START: State =
    State { font: Font::HELVETICA, size: 12.0, leading: 14.4, matrix: IDENTITY, line_width: 1.0, stroke: None };

/// What is painted of a shape. The inside is what lines cross an odd number of
/// times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paint {
    Stroke,
    Fill,
    Both,
}

pub(crate) struct Canvas {
    document: Document,
    size: (f64, f64),
    /// What is said before everything else on a page.
    preamble: String,
    code: Vec<String>,
    state: State,
    saved: Vec<State>,
    images: Vec<String>,
    links: Vec<usize>,
}

impl Canvas {
    pub fn new(size: (f64, f64)) -> Canvas {
        let mut document = Document::new();
        let preamble = format!("1 0 0 1 0 0 cm  BT /{} 12 Tf 14.4 TL ET", document.font(START.font));
        Canvas {
            document,
            size,
            preamble,
            code: Vec::new(),
            state: START,
            saved: Vec::new(),
            images: Vec::new(),
            links: Vec::new(),
        }
    }

    pub fn set_page_size(&mut self, size: (f64, f64)) {
        self.size = size;
    }

    /// Ends the page and starts the next one.
    pub fn show_page(&mut self) {
        let mut code = std::mem::take(&mut self.preamble);
        self.preamble = code.clone();
        for line in self.code.drain(..) {
            code.push('\n');
            code += &line;
        }
        code += "\n \n";
        self.document.page(Page {
            size: self.size,
            code,
            images: std::mem::take(&mut self.images),
            links: std::mem::take(&mut self.links),
        });
        self.state = START;
        self.saved.clear();
    }

    /// The file. Nothing if a link leads nowhere.
    pub fn finish(mut self, info: &Info) -> Option<Vec<u8>> {
        if !self.code.is_empty() {
            self.show_page();
        }
        self.document.write(info)
    }

    pub fn push(&mut self, line: impl Into<String>) {
        self.code.push(line.into());
    }

    pub fn save(&mut self) {
        self.saved.push(self.state);
        self.push("q");
    }

    pub fn restore(&mut self) {
        self.push("Q");
        self.state = self.saved.pop().expect("a saved state");
    }

    pub fn transform(&mut self, matrix: [f64; 6]) {
        self.state.matrix = product(self.state.matrix, matrix);
        // Changes that follow each other are written as one, from the
        // numbers as they were written.
        if let Some(last) = self.code.last_mut()
            && let Some(written) = last.strip_suffix(" cm")
        {
            let mut before = [0.0; 6];
            for (place, text) in before.iter_mut().zip(written.split(' ')) {
                *place = text.parse().expect("a number");
            }
            *last = format!("{} cm", numbers(&product(before, matrix)));
        } else {
            self.push(format!("{} cm", numbers(&matrix)));
        }
    }

    pub fn translate(&mut self, x: f64, y: f64) {
        self.transform([1.0, 0.0, 0.0, 1.0, x, y]);
    }

    pub fn scale(&mut self, x: f64, y: f64) {
        self.transform([x, 0.0, 0.0, y, 0.0, 0.0]);
    }

    pub fn rotate(&mut self, degrees: f64) {
        let angle = degrees * std::f64::consts::PI / 180.0;
        let (sin, cos) = angle.sin_cos();
        self.transform([cos, sin, -sin, cos, 0.0, 0.0]);
    }

    /// Where a point is on the page.
    pub fn position(&self, x: f64, y: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.state.matrix;
        (a * x + c * y + e, b * x + d * y + f)
    }

    pub fn fill_color(&mut self, color: Color) {
        self.document.has_colors = true;
        self.push(format!("{} rg", numbers(&color.0)));
    }

    pub fn stroke_color(&mut self, color: Color) {
        self.document.has_colors = true;
        self.state.stroke = Some(color);
        self.push(format!("{} RG", numbers(&color.0)));
    }

    pub fn stroke(&self) -> Option<Color> {
        self.state.stroke
    }

    pub fn line_width(&mut self, width: f64) {
        self.state.line_width = width;
        self.push(format!("{} w", number(width)));
    }

    /// 0 for lines that end where they end, 1 for round ends, 2 for square ones.
    pub fn line_cap(&mut self, cap: u8) {
        self.push(format!("{cap} J"));
    }

    pub fn line_join(&mut self, join: u8) {
        self.push(format!("{join} j"));
    }

    pub fn line(&mut self, from: (f64, f64), to: (f64, f64)) {
        self.push(format!("n {} m {} l S", numbers(&[from.0, from.1]), numbers(&[to.0, to.1])));
    }

    pub fn rect(&mut self, x: f64, y: f64, width: f64, height: f64, paint: Paint) {
        self.push(format!("n {} re {}", numbers(&[x, y, width, height]), paint.operator()));
    }

    pub fn round_rect(&mut self, x: f64, y: f64, width: f64, height: f64, radius: f64, paint: Paint) {
        let (left, right) = (x.min(x + width), x.max(x + width));
        let (bottom, top) = (y.min(y + height), y.max(y + height));
        let near = 0.4472 * radius;
        let lines = [
            format!("{} m", numbers(&[left + radius, bottom])),
            format!("{} l", numbers(&[right - radius, bottom])),
            format!("{} c", numbers(&[right - near, bottom, right, bottom + near, right, bottom + radius])),
            format!("{} l", numbers(&[right, top - radius])),
            format!("{} c", numbers(&[right, top - near, right - near, top, right - radius, top])),
            format!("{} l", numbers(&[left + radius, top])),
            format!("{} c", numbers(&[left + near, top, left, top - near, left, top - radius])),
            format!("{} l", numbers(&[left, bottom + radius])),
            format!("{} c", numbers(&[left, bottom + near, left + near, bottom, left + radius, bottom])),
        ];
        self.push("n");
        self.code.extend(lines);
        self.push("h");
        self.push(paint.operator());
    }

    /// A picture in a rectangle. `false` if its file cannot be read.
    pub fn image(&mut self, file: &[u8], x: f64, y: f64, width: f64, height: f64) -> bool {
        let Some((name, pixels)) = image::read(file) else { return false };
        let name = self.document.image(&name, || pixels);
        self.save();
        self.translate(x, y);
        self.scale(width, height);
        self.push(format!("/{name} Do"));
        self.restore();
        self.images.push(name);
        true
    }

    /// A formula whose lower left corner is at a point.
    pub fn formula(&mut self, formula: &Formula, x: f64, y: f64, scale: f64) {
        self.save();
        self.translate(x, y);
        self.scale(scale, scale);
        // The drawing, its first state and the drawing as a group.
        self.save();
        self.transform(IDENTITY);
        self.save();
        self.transform(IDENTITY);
        self.stroke_color(Color([0.0; 3]));
        self.line_style(1.0);
        self.fill_color(Color([0.0; 3]));
        self.set_font(Font::HELVETICA, 10.0, 12.0);
        self.set_font(Font::HELVETICA, 10.0, 12.0);
        self.save();
        self.transform(IDENTITY);
        let (left, top) = formula.origin();
        self.group(formula.shapes(), [1.0, 0.0, 0.0, -1.0, -left, top + formula.drawing_height()]);
        for _ in 0..4 {
            self.restore();
        }
    }

    fn group(&mut self, shapes: &[Shape], matrix: [f64; 6]) {
        self.save();
        self.transform(matrix);
        for shape in shapes {
            match shape {
                Shape::Group(shapes) => self.group(shapes, IDENTITY),
                Shape::Path(steps, paint) => {
                    self.save();
                    let operator = self.set_paint(paint);
                    let mut code = String::from("n");
                    for step in steps {
                        code.push(' ');
                        code += &match step {
                            Step::Move(x, y) => format!("{} m", numbers(&[*x, *y])),
                            Step::Line(x, y) => format!("{} l", numbers(&[*x, *y])),
                            Step::Curve(points) => format!("{} c", numbers(points)),
                            Step::Close => "h".into(),
                        };
                    }
                    self.push(code);
                    self.push(operator);
                    self.restore();
                }
                Shape::Rect(rect, paint) => {
                    self.save();
                    let operator = self.set_paint(paint);
                    self.push(format!("n {} re {operator}", numbers(rect)));
                    self.restore();
                }
            }
        }
        self.restore();
    }

    /// Says the colours of a shape and gives the operator that paints it.
    fn set_paint(&mut self, paint: &mathdraw::Paint) -> &'static str {
        let color = |text| formula::color(text).flatten();
        let (fill, stroke) = (color(&paint.fill), color(&paint.stroke));
        if let Some(fill) = fill {
            self.fill_color(fill);
        }
        if let Some(stroke) = stroke {
            self.stroke_color(stroke);
        }
        self.line_style(paint.width);
        match (fill, stroke) {
            (None, None) => "n",
            (Some(_), None) => Paint::Fill.operator(),
            (None, Some(_)) => Paint::Stroke.operator(),
            (Some(_), Some(_)) => Paint::Both.operator(),
        }
    }

    fn line_style(&mut self, width: f64) {
        self.line_width(width);
        self.line_cap(0);
        self.line_join(0);
        self.push("[] 0 d");
    }

    /// Makes a rectangle, given by two corners, lead somewhere.
    pub fn link(&mut self, corners: [f64; 4], target: Target) {
        let [x0, y0, x1, y1] = corners;
        let points = [(x0, y0), (x1, y1), (x0, y1), (x1, y0)].map(|(x, y)| self.position(x, y));
        let least = |f: fn(&(f64, f64)) -> f64| points.iter().map(f).fold(f64::INFINITY, f64::min);
        let most = |f: fn(&(f64, f64)) -> f64| points.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
        let bounds = [least(|p| p.0), least(|p| p.1), most(|p| p.0), most(|p| p.1)];
        let link = self.document.link(bounds, target);
        self.links.push(link);
    }

    /// Lets links lead to a point of this page.
    pub fn mark(&mut self, name: &str, x: f64, y: f64) {
        let (left, top) = self.position(x, y);
        let page = self.document.page_count();
        self.document.places.insert(name.into(), Place { page, left, top });
    }

    pub fn set_font(&mut self, font: Font, size: f64, leading: f64) {
        (self.state.font, self.state.size, self.state.leading) = (font, size, leading);
        if font != Font::Unicode {
            let name = self.document.font(font);
            self.push(format!("BT /{name} {} Tf {} TL ET", number(size), number(leading)));
        }
    }

    /// Starts text at a point; `draw` puts it on the page.
    pub fn text(&self, x: f64, y: f64) -> Text {
        let State { font, size, leading, .. } = self.state;
        let code = vec!["BT".into(), format!("1 0 0 1 {} Tm", numbers(&[x, y]))];
        Text { code, font: Some((font, size)), leading: Some(leading), word_space: 0.0, set: None, start: (x, y) }
    }

    pub fn draw(&mut self, text: Text) {
        self.push(text.code.join(" ") + " ET");
    }
}

fn product([a0, b0, c0, d0, e0, f0]: [f64; 6], [a, b, c, d, e, f]: [f64; 6]) -> [f64; 6] {
    [
        a0 * a + c0 * b,
        b0 * a + d0 * b,
        a0 * c + c0 * d,
        b0 * c + d0 * d,
        a0 * e + c0 * f + e0,
        b0 * e + d0 * f + f0,
    ]
}

impl Paint {
    pub fn operator(self) -> &'static str {
        match self {
            Paint::Stroke => "S",
            Paint::Fill => "f*",
            Paint::Both => "B*",
        }
    }
}

/// Text that is being put together.
pub(crate) struct Text {
    code: Vec<String>,
    /// Nothing if it is to be said again.
    pub font: Option<(Font, f64)>,
    pub leading: Option<f64>,
    pub word_space: f64,
    /// The set of the characters of DejaVu Sans that is in use.
    set: Option<usize>,
    /// Where the line starts.
    pub start: (f64, f64),
}

impl Text {
    pub fn push(&mut self, code: impl Into<String>) {
        self.code.push(code.into());
    }

    pub fn move_to(&mut self, x: f64, y: f64) {
        self.push(format!("1 0 0 1 {} Tm", numbers(&[x, y])));
        self.start = (x, y);
    }

    /// Moves the start of the line to the right.
    pub fn move_by(&mut self, mut x: f64) {
        if x.abs() <= 1e-6 {
            return;
        }
        if let Some(written) = self.code.last().and_then(|last| last.strip_suffix(" 0 Td")) {
            let last: f64 = written.parse().expect("a number");
            self.code.pop();
            x += last;
            self.start.0 -= last;
        }
        self.push(format!("{} 0 Td", number(x)));
        self.start.0 += x;
    }

    /// Sets the distance of lines too, if it is given.
    pub fn set_font(&mut self, canvas: &mut Canvas, font: Font, size: f64, leading: Option<f64>) {
        self.font = Some((font, size));
        if leading.is_some() {
            self.leading = leading;
        }
        if font == Font::Unicode {
            self.set = None;
            return;
        }
        let name = canvas.document.font(font);
        let leading = leading.map(|leading| format!(" {} TL", number(leading))).unwrap_or_default();
        self.push(format!("/{name} {} Tf{leading}", number(size)));
    }

    pub fn set_leading(&mut self, leading: f64) {
        self.leading = Some(leading);
        self.push(format!("{} TL", number(leading)));
    }

    pub fn set_word_space(&mut self, space: f64) {
        self.word_space = space;
        self.push(format!("{} Tw", number(space)));
    }

    pub fn set_rise(&mut self, rise: f64) {
        let code = format!("{} Ts", number(rise));
        match self.code.last_mut() {
            Some(last) if last.ends_with(" Ts") => *last = code,
            _ => self.push(code),
        }
    }

    pub fn fill_color(&mut self, canvas: &mut Canvas, color: Color) {
        canvas.document.has_colors = true;
        self.push(format!("{} rg", numbers(&color.0)));
    }

    pub fn show(&mut self, canvas: &mut Canvas, text: &str) {
        let shown = self.shown(canvas, text);
        self.push(shown);
    }

    /// Text and the start of the next line.
    pub fn show_line(&mut self, canvas: &mut Canvas, text: &str) {
        let shown = self.shown(canvas, text);
        self.push(shown + " T*");
    }

    fn shown(&mut self, canvas: &mut Canvas, text: &str) -> String {
        let Some((font, size)) = self.font else { return String::new() };
        let sizes = format!("{} Tf {} TL", number(size), number(self.leading.unwrap_or(0.0)));
        let mut parts = Vec::new();
        match font {
            Font::Unicode => {
                for (set, bytes) in canvas.document.split(text) {
                    if self.set != Some(set) {
                        self.set = Some(set);
                        parts.push(format!("/{}+{set} {sizes}", canvas.document.font(font)));
                    }
                    parts.push(format!("({}) Tj", escape(&bytes)));
                }
            }
            Font::Cid(_) => {
                let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
                parts.push(format!("/{} {sizes}", canvas.document.font(font)));
                parts.push(format!("({}) Tj", escape(&bytes)));
            }
            Font::Standard(_) => {
                let mut last = font;
                for run in font.runs(text) {
                    if run.font != last {
                        parts.push(format!("/{} {sizes}", canvas.document.font(run.font)));
                        last = run.font;
                    }
                    parts.push(format!("({}) Tj", escape(&run.bytes)));
                }
                if last != font {
                    parts.push(format!("/{} {sizes}", canvas.document.font(font)));
                }
            }
        }
        parts.join(" ")
    }
}
