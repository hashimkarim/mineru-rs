//! The kinds of records in presentations.

use std::ops::Range;

pub const DOCUMENT: u16 = 1000;
/// The size of slides, among others.
pub const SIZE: u16 = 1001;
pub const SLIDE: u16 = 1006;
pub const SLIDE_ATOM: u16 = 1007;
pub const NOTES: u16 = 1008;
pub const NOTES_ATOM: u16 = 1009;
/// An entry of a list of slides, masters or notes.
pub const PERSIST: u16 = 1011;
pub const MASTER: u16 = 1016;
pub const OBJECT_NUMBER: u16 = 3009;
pub const PLACEHOLDER: u16 = 3011;
/// Names a text in the list of slides.
pub const OUTLINE: u16 = 3998;
pub const TEXT_HEADER: u16 = 3999;
pub const CHARS: u16 = 4000;
pub const STYLES: u16 = 4001;
pub const MASTER_STYLES: u16 = 4003;
pub const BYTES: u16 = 4008;
pub const NUMBERINGS: u16 = 4012;
pub const STRING: u16 = 4026;
pub const OBJECT: u16 = 4035;
pub const LINK_ATOM: u16 = 4051;
pub const LINK: u16 = 4055;
/// The part of a text that the action before it belongs to.
pub const ACTION_PLACE: u16 = 4063;
pub const LIST: u16 = 4080;
pub const ACTION: u16 = 4083;
pub const EDIT: u16 = 4085;
pub const USER: u16 = 4086;
pub const OBJECT_DATA: u16 = 4113;
pub const TAG: u16 = 5002;
pub const TAG_DATA: u16 = 5003;
pub const PLACES: u16 = 6002;
pub const PASSWORD: u16 = 12052;
pub const GROUP_CONTAINER: u16 = 0xf003;
pub const GROUP: u16 = 0xf009;
pub const TEXT_BOX: u16 = 0xf00d;
pub const CHILD_ANCHOR: u16 = 0xf00f;
pub const CLIENT_DATA: u16 = 0xf011;

/// Containers with data of newer versions in another form.
pub const OPAQUE: Range<u16> = 1053..1065;

/// The property of a group that says whether it is a table.
pub const TABLE_FLAGS: u16 = 927;
/// The flag of a shape that is the background of a slide.
pub const BACKGROUND: u32 = 1024;

/// The programs of embedded objects.
pub const GRAPH: u32 = 4;
pub const EQUATION: u32 = 6;
pub const EXCEL_CHART: u32 = 14;
