//! What stands in the database: the port of `rows.py` and, as far as it is
//! the same, of `types.py`.

use blocks::document::Tier;
use rusqlite::types::FromSql;
use rusqlite::{Error, Result, Row};
use serde::{Serialize, Serializer};

use crate::names::{FileStatus, ParseStatus, ScanKind, ScanSource, ScanStatus, WatchStatus};
use crate::pages::Pages;

/// Something that can be read from a column.
trait Cell: Sized {
    fn cell(row: &Row, name: &str) -> Result<Self>;
}

/// Columns that a query does not give are empty.
fn optional<T: FromSql>(row: &Row, name: &str) -> Result<Option<T>> {
    match row.get(name) {
        Err(Error::InvalidColumnName(_)) => Ok(None),
        result => result,
    }
}

macro_rules! cells {
    ($($kind:ty)*) => {$(
        impl Cell for $kind {
            fn cell(row: &Row, name: &str) -> Result<Self> {
                row.get(name)
            }
        }
    )*};
}

cells! { i64 bool String FileStatus ParseStatus ScanKind ScanSource ScanStatus WatchStatus }

impl Cell for Option<i64> {
    fn cell(row: &Row, name: &str) -> Result<Self> {
        optional(row, name)
    }
}

impl Cell for Option<String> {
    fn cell(row: &Row, name: &str) -> Result<Self> {
        optional(row, name)
    }
}

impl Cell for Option<Tier> {
    fn cell(row: &Row, name: &str) -> Result<Self> {
        let text: Option<String> = row.get(name)?;
        let unknown = |text: String| Error::InvalidColumnType(0, text, rusqlite::types::Type::Text);
        text.map(|text| Tier::named(&text).ok_or_else(|| unknown(text))).transpose()
    }
}

impl Cell for Tier {
    fn cell(row: &Row, name: &str) -> Result<Self> {
        Option::<Tier>::cell(row, name)?.ok_or_else(|| Error::InvalidColumnName(name.into()))
    }
}

macro_rules! rows {
    ($($(#[$note:meta])* $kind:ident { $($(#[$about:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$note])*
        #[derive(Clone, Debug, Serialize)]
        pub struct $kind { $($(#[$about])* pub $field: $type),* }

        impl $kind {
            pub fn read(row: &Row) -> Result<Self> {
                Ok(Self { $($field: Cell::cell(row, stringify!($field))?),* })
            }
        }
    )*};
}

/// Pages as they are written now, whoever wrote them.
fn normal_range<S: Serializer>(text: &str, to: S) -> std::result::Result<S::Ok, S::Error> {
    let pages = Pages::read(text).map_err(serde::ser::Error::custom)?;
    to.collect_str(&pages)
}

rows! {
    /// A file in a folder.
    File {
        #[serde(skip)]
        id: i64,
        filename: String,
        path: String,
        ext: String,
        size_bytes: i64,
        mtime_ms: i64,
        /// Empty until the file was read.
        sha256: Option<String>,
        short_id: Option<String>,
        watch_id: Option<i64>,
        status: FileStatus,
        error_code: Option<String>,
        error_msg: Option<String>,
        deleted_at: Option<i64>,
        first_seen_at: i64,
        updated_at: i64,
    }

    /// The content of files, which may be in more than one place.
    Doc {
        sha256: String,
        short_id: String,
        size_bytes: i64,
        file_type: Option<String>,
        title: Option<String>,
        author: Option<String>,
        subject: Option<String>,
        keywords: Option<String>,
        page_count: Option<i64>,
        language: Option<String>,
        is_image_based: bool,
        meta_tier: Option<Tier>,
        error_code: Option<String>,
        error_msg: Option<String>,
        first_seen_at: i64,
        updated_at: i64,
    }

    /// Some pages of a document that are, were or shall be read.
    Batch {
        id: i64,
        sha256: String,
        short_id: Option<String>,
        tier: Tier,
        #[serde(serialize_with = "normal_range")]
        page_range: String,
        status: ParseStatus,
        priority: i64,
        privacy: String,
        via: Option<String>,
        created_at: i64,
        updated_at: i64,
        done_at: Option<i64>,
        error_code: Option<String>,
        error_msg: Option<String>,
        /// The digest of the plan by which long pages were divided.
        #[serde(skip)]
        pagination_plan_sha256: Option<String>,
        /// The pages that the document had when the work was taken.
        #[serde(skip)]
        coordinate_page_count: Option<i64>,
    }

    /// A search for files in a folder.
    Scan {
        id: i64,
        path: String,
        kind: ScanKind,
        source: ScanSource,
        watch_id: Option<i64>,
        status: ScanStatus,
        files_seen: i64,
        files_refreshed: i64,
        files_new: i64,
        files_changed: i64,
        files_deleted: i64,
        files_unreachable: i64,
        files_error: i64,
        files_unsupported: i64,
        files_excluded: i64,
        error_code: Option<String>,
        error_msg: Option<String>,
        started_at: Option<i64>,
        finished_at: Option<i64>,
        created_at: i64,
        updated_at: i64,
    }

    /// A folder whose files are kept in the library.
    Watch {
        id: i64,
        path: String,
        label: Option<String>,
        /// Whether it is on a disk that may be taken away.
        removable: bool,
        enabled: bool,
        recursive: bool,
        status: WatchStatus,
        unreachable_at: Option<i64>,
        last_scan_at: Option<i64>,
        last_scan_files: i64,
        created_at: i64,
        updated_at: i64,
    }

    /// Paths that are left out.
    ExcludeRule {
        id: i64,
        pattern: String,
        name: Option<String>,
        enabled: bool,
        priority: i64,
        hit_count: i64,
        created_at: i64,
        updated_at: i64,
    }

    /// How files with some path are read at first.
    ParsingRule {
        id: i64,
        pattern: String,
        name: Option<String>,
        tier: Option<Tier>,
        page_range: Option<String>,
        remote: bool,
        enabled: bool,
        priority: i64,
        hit_count: i64,
        created_at: i64,
        updated_at: i64,
    }
}
