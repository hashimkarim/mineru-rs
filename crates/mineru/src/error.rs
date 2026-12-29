//! Why a document could not be converted.

use std::fmt;

/// The codes that MinerU's programs and servers report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    InvalidRequest,
    PageRangeInvalid,
    FileNotFound,
    FilePermissionDenied,
    FileTypeUnsupported,
    FileCorrupted,
    FileEncrypted,
    ResourceLimit,
    ParseFailed,
}

wire::choice! {
    Code {
        InvalidRequest, PageRangeInvalid, FileNotFound, FilePermissionDenied, FileTypeUnsupported, FileCorrupted,
        FileEncrypted, ResourceLimit, ParseFailed,
    }
}

impl Code {
    pub fn name(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::PageRangeInvalid => "page_range_invalid",
            Self::FileNotFound => "file_not_found",
            Self::FilePermissionDenied => "file_permission_denied",
            Self::FileTypeUnsupported => "file_type_unsupported",
            Self::FileCorrupted => "file_corrupted",
            Self::FileEncrypted => "file_encrypted",
            Self::ResourceLimit => "resource_limit",
            Self::ParseFailed => "parse_failed",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Error {
    pub code: Code,
    pub message: String,
    /// The file ended the process that read it. Others may still be fine.
    pub is_fatal: bool,
}

impl Error {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self { code, message: message.into(), is_fatal: false }
    }

    pub fn failed(cause: impl fmt::Display) -> Self {
        Self::new(Code::ParseFailed, cause.to_string())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl From<pack::Error> for Error {
    fn from(e: pack::Error) -> Self {
        let code = match &e {
            pack::Error::Limit(_) => Code::ResourceLimit,
            pack::Error::Corrupted(_) => Code::FileCorrupted,
            pack::Error::Unusable(_) | pack::Error::Packing(_) => Code::ParseFailed,
        };
        Self::new(code, e.to_string())
    }
}

impl From<pdfium::Error> for Error {
    fn from(e: pdfium::Error) -> Self {
        // `FPDF_ERR_FORMAT` and `FPDF_ERR_PASSWORD`
        let code = match e.code {
            Some(3) => Code::FileCorrupted,
            Some(4) => Code::FileEncrypted,
            _ => Code::ParseFailed,
        };
        Self::new(code, e.message)
    }
}

impl From<vision::Error> for Error {
    fn from(e: vision::Error) -> Self {
        Self::failed(e)
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
