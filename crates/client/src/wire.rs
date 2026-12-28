//! What parse servers say about tasks.

use std::collections::BTreeMap;

use mineru::error::{Code, Error};
use serde::{Deserialize, Serialize};

/// What an answer says about an error.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
}

impl Detail {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into(), param: None }
    }
}

impl From<Error> for Detail {
    fn from(e: Error) -> Self {
        let param = match e.code {
            Code::PageRangeInvalid => Some("page_range".into()),
            Code::FileTypeUnsupported => Some("input".into()),
            _ => None,
        };
        Self { param, ..Self::new(e.code.name(), e.message) }
    }
}

/// How a task or a file is getting on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    #[default]
    WaitingFile,
    Pending,
    Running,
    Completed,
    /// Some files of the task failed.
    Partial,
    Failed,
    Canceled,
}

impl Status {
    pub fn is_final(self) -> bool {
        matches!(self, Self::Completed | Self::Partial | Self::Failed | Self::Canceled)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::WaitingFile => "waiting-file",
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
        }
    }
}

/// How a file was converted.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Parsed {
    pub tier: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parser_version: Option<String>,
}

/// Where a file is to be sent.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Link {
    pub url: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub expires_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileState {
    pub file_id: String,
    pub file_name: String,
    pub status: Status,
    #[serde(default)]
    pub bytes: Option<u64>,
    #[serde(default)]
    pub upload: Option<Link>,
    #[serde(default)]
    pub parse: Option<Parsed>,
    #[serde(default)]
    pub result_url: Option<String>,
    #[serde(default)]
    pub error: Option<Detail>,
}

/// A task with one file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskState {
    pub task_id: String,
    pub status: Status,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub output_formats: Vec<String>,
    pub files: Vec<FileState>,
    #[serde(default)]
    pub error: Option<Detail>,
}

impl TaskState {
    pub fn file(&self) -> &FileState {
        &self.files[0]
    }

    /// Whether this can be the state of a task with one file.
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        let [file] = &self.files[..] else { return Err("a task has another number of files") };
        if matches!(self.task_id.as_str(), "" | "." | "..") || file.file_id.is_empty() {
            return Err("a name is missing or wrong");
        }
        if file.upload.is_some() && file.status != Status::WaitingFile {
            return Err("a file that is there cannot be sent");
        }
        Ok(())
    }

    /// Whether this is a later state of `earlier`.
    pub(crate) fn follows(&self, earlier: &Self) -> Result<(), &'static str> {
        let (file, before) = (self.file(), earlier.file());
        if self.task_id != earlier.task_id || file.file_id != before.file_id || file.file_name != before.file_name {
            return Err("the task has become another one");
        }
        if before.bytes.is_some() && file.bytes != before.bytes || self.output_formats != earlier.output_formats {
            return Err("the file or the formats have changed");
        }
        if file.status == Status::Completed && file.result_url.is_none() {
            return Err("a file is done, but has no result");
        }
        Ok(())
    }
}
