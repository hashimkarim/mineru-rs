//! How the parts of a document look: the port of `pdf/styles.py`.

use std::rc::Rc;

use typeset::{Align, Color, Font, Frame, Style};

pub const ACCENT: Color = Color::hex(0x0b6fc2);
pub const MUTED: Color = Color::hex(0x6b7280);
const WHITE: Color = Color::hex(0xffffff);
const BORDER: Color = Color::hex(0xd1d5db);
const SURFACE: Color = Color::hex(0xf8fafc);
const TEXT: Color = Color::hex(0x1f2937);

pub struct Styles {
    pub body: Rc<Style>,
    pub headings: [Rc<Style>; 6],
    pub caption: Rc<Style>,
    pub footnote: Rc<Style>,
    pub code: Rc<Style>,
    /// Tables that are only text with blanks.
    pub plain_table: Rc<Style>,
    pub formula: Rc<Style>,
    pub placeholder: Rc<Style>,
    pub cell: Rc<Style>,
    pub header: Rc<Style>,
}

impl Styles {
    pub fn new() -> Styles {
        let body = Style {
            font: Font::HELVETICA,
            size: 10.5,
            leading: 16.0,
            color: TEXT,
            align: Align::Left,
            space_before: 0.0,
            space_after: 7.0,
            left: 0.0,
            first_left: 0.0,
            keep_with_next: false,
            background: None,
            border: None,
            padding: 0.0,
            is_cjk: false,
            has_high_lines: false,
            allows_single_lines: false,
        };
        let sized = |size, leading| Style { size, leading, ..body.clone() };
        let spaced = |style, (space_before, space_after)| Style { space_before, space_after, ..style };
        let heading = |level: usize, size: f64| {
            let spaces = if level <= 3 { (10.0, 6.0) } else { (8.0, 4.0) };
            let style = Style { font: Font::HELVETICA_BOLD, keep_with_next: true, ..sized(size, size * 1.3) };
            Rc::new(spaced(style, spaces))
        };
        let code = Style {
            font: Font::COURIER,
            background: Some(SURFACE),
            border: Some((BORDER, 0.5, 3.0)),
            padding: 7.0,
            ..spaced(sized(8.5, 11.0), (5.0, 7.0))
        };
        let formula = Style { font: Font::COURIER, color: MUTED, align: Align::Center, ..sized(9.0, 13.0) };
        let cell = Style { allows_single_lines: true, ..spaced(sized(8.5, 11.0), (0.0, 0.0)) };
        Styles {
            headings: [
                heading(1, 20.0),
                heading(2, 16.0),
                heading(3, 14.0),
                heading(4, 12.0),
                heading(5, 11.0),
                heading(6, 10.0),
            ],
            caption: Rc::new(spaced(Style { color: MUTED, ..sized(9.0, 12.0) }, (3.0, 5.0))),
            footnote: Rc::new(spaced(Style { color: MUTED, ..sized(8.5, 11.0) }, (2.0, 4.0))),
            plain_table: Rc::new(Style { background: Some(WHITE), padding: 5.0, ..code.clone() }),
            code: Rc::new(code),
            formula: Rc::new(spaced(formula, (5.0, 6.0))),
            placeholder: Rc::new(spaced(Style { color: MUTED, ..sized(9.0, 12.0) }, (0.0, 0.0))),
            header: Rc::new(Style { font: Font::HELVETICA_BOLD, ..cell.clone() }),
            cell: Rc::new(cell),
            body: Rc::new(body),
        }
    }

    pub fn heading(&self, level: i64) -> &Rc<Style> {
        &self.headings[level.clamp(1, 6) as usize - 1]
    }

    /// Without boxes around code, for pages like those of the source.
    pub fn without_boxes(mut self) -> Styles {
        for style in [&mut self.code, &mut self.plain_table] {
            *style = Rc::new(Style { background: None, border: None, padding: 0.0, ..(**style).clone() });
        }
        self
    }
}

/// The lines of tables with a room in their cells.
pub fn grid(across: f64, along: f64) -> Frame {
    Frame { line_width: 0.5, line_color: BORDER, background: SURFACE, padding: (across, along), is_grid: true }
}

/// The box around what stands for something that cannot be shown.
pub const BOX: Frame =
    Frame { line_width: 0.6, line_color: BORDER, background: SURFACE, padding: (8.0, 6.0), is_grid: false };
