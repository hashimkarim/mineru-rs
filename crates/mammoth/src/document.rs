//! What a Word document says, without how it is stored.

/// The place of a paragraph in a list.
#[derive(Clone, PartialEq, Debug)]
pub struct Level {
    pub index: String,
    pub is_ordered: bool,
}

/// The style of an element: its identifier and its name.
#[derive(Clone, Default, Debug)]
pub struct Style {
    pub id: Option<String>,
    pub name: Option<String>,
}

#[derive(Clone, Default, Debug)]
pub struct Look {
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_underline: bool,
    pub is_strikethrough: bool,
    pub is_all_caps: bool,
    pub is_small_caps: bool,
    pub vertical: Option<String>,
    pub highlight: Option<String>,
}

#[derive(Clone, Debug)]
pub enum Link {
    Href(String),
    Anchor(String),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum NoteKind {
    Footnote,
    Endnote,
}

impl NoteKind {
    pub fn name(self) -> &'static str {
        match self {
            NoteKind::Footnote => "footnote",
            NoteKind::Endnote => "endnote",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Image {
    pub alt: Option<String>,
    pub media_type: Option<String>,
    /// The name of the file in the archive; images elsewhere are not read.
    pub path: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub children: Vec<Node>,
    pub colspan: i64,
    pub rowspan: i64,
    /// Whether it continues the cell above; settled once the table is read.
    pub is_continued: bool,
}

#[derive(Clone, Debug)]
pub enum Node {
    Paragraph { children: Vec<Node>, style: Style, level: Option<Level> },
    Run { children: Vec<Node>, style: Style, look: Box<Look> },
    Text(String),
    Hyperlink { children: Vec<Node>, link: Link, target_frame: Option<String> },
    Checkbox(bool),
    Bookmark(String),
    Tab,
    Table { children: Vec<Node>, style: Style },
    Row { children: Vec<Node>, is_header: bool },
    Cell(Cell),
    Break(&'static str),
    Image(Image),
    NoteReference(NoteKind, String),
    CommentReference(String),
}

impl Node {
    pub fn children_mut(&mut self) -> Option<&mut Vec<Node>> {
        match self {
            Node::Paragraph { children, .. }
            | Node::Run { children, .. }
            | Node::Hyperlink { children, .. }
            | Node::Table { children, .. }
            | Node::Row { children, .. } => Some(children),
            Node::Cell(cell) => Some(&mut cell.children),
            _ => None,
        }
    }
}

pub struct Note {
    pub kind: NoteKind,
    pub id: String,
    pub body: Vec<Node>,
}

pub struct Comment {
    pub id: String,
    pub body: Vec<Node>,
    pub initials: Option<String>,
}

pub struct Document {
    pub children: Vec<Node>,
    pub notes: Vec<Note>,
    pub comments: Vec<Comment>,
}
