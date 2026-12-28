//! Why something was not done: the port of `errors.py`.

use std::fmt;

use serde::Serialize;

#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub code: String,
    pub message: String,
    /// What was wrong in the request.
    pub param: Option<String>,
}

/// Work that may panic, as a file can have what nobody thought of.
pub fn caught<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err(Fault::internal("the work ended with a panic")))
}

pub type Result<T> = std::result::Result<T, Fault>;

impl Fault {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into(), param: None }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new("invalid_request", message)
    }

    pub fn internal(cause: impl fmt::Display) -> Self {
        Self::new("internal_error", cause.to_string())
    }

    pub fn at(mut self, param: &str) -> Self {
        self.param = Some(param.into());
        self
    }

    pub fn kind(&self) -> &'static str {
        kind(&self.code)
    }

    pub fn status(&self) -> u16 {
        match (self.code.as_str(), self.kind()) {
            (
                "file_not_found"
                | "asset_not_available"
                | "block_not_found"
                | "doc_not_found"
                | "job_not_found"
                | "model_not_found"
                | "not_cached"
                | "page_not_cached"
                | "rule_not_found"
                | "scan_not_found"
                | "tier_not_cached"
                | "upload_not_found"
                | "watch_not_found",
                _,
            ) => 404,
            ("remote_timeout" | "remote_unreachable" | "server_busy", _) => 503,
            (_, "invalid_request_error") => 400,
            (_, "authentication_error") => 401,
            (_, "permission_error") => 403,
            (_, "rate_limit_error") => 429,
            (_, "engine_error") => 503,
            (_, "timeout_error") => 408,
            _ => 500,
        }
    }

    /// As far as the database keeps it.
    pub fn short(&self) -> &str {
        pyext::slice(&self.message, 0, 500)
    }
}

fn kind(code: &str) -> &'static str {
    match code {
        "invalid_request"
        | "unsupported_output_format"
        | "unsupported_source"
        | "page_range_invalid"
        | "file_type_unsupported"
        | "parse_not_required"
        | "file_encrypted"
        | "file_corrupted"
        | "file_too_large"
        | "resource_limit"
        | "file_not_found"
        | "file_permission_denied"
        | "file_hash_mismatch"
        | "image_output_extension_unsupported"
        | "bytes_mismatch"
        | "upload_not_found"
        | "upload_not_ready"
        | "upload_expired"
        | "job_not_found"
        | "job_already_terminal"
        | "model_not_found"
        | "not_cached"
        | "no_accessible_file"
        | "asset_not_available"
        | "block_not_found"
        | "doc_not_found"
        | "page_not_cached"
        | "parse_server_dependency_missing"
        | "parse_server_model_not_ready"
        | "tier_not_cached"
        | "bbox_not_available"
        | "context_not_applicable"
        | "format_not_supported"
        | "invalid_config_key"
        | "invalid_config_value"
        | "invalid_locator"
        | "multi_page_image_not_supported"
        | "rule_not_found"
        | "scan_not_found"
        | "stat_failed"
        | "remote_unsupported_for_file_type"
        | "tier_mismatch"
        | "tier_unsupported_for_file_type"
        | "tier_unsupported_for_remote"
        | "watch_not_found" => "invalid_request_error",
        "invalid_api_key" | "invalid_doclib_token" => "authentication_error",
        "feature_requires_api_key" | "list_requires_api_key" | "quota_exceeded" => "permission_error",
        "rate_limit_exceeded" => "rate_limit_error",
        "no_engine"
        | "engine_unavailable"
        | "engine_dead"
        | "parse_empty"
        | "parse_failed"
        | "parse_page_remap_failed"
        | "parse_timeout"
        | "quality_tier_unavailable"
        | "model_preload_dependency_missing"
        | "model_preload_files_missing"
        | "model_preload_device_unavailable"
        | "model_preload_failed" => "engine_error",
        "parse_wait_timeout" => "timeout_error",
        "internal_error" | "cli_internal_error" => "internal_error",
        _ => "api_error",
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if self.message.is_empty() { &self.code } else { &self.message })
    }
}

impl std::error::Error for Fault {}

impl Serialize for Fault {
    fn serialize<S: serde::Serializer>(&self, to: S) -> std::result::Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Form<'a> {
            r#type: &'a str,
            code: &'a str,
            message: &'a str,
            param: Option<&'a str>,
        }
        let Self { code, message, param } = self;
        Form { r#type: self.kind(), code, message, param: param.as_deref() }.serialize(to)
    }
}

impl From<rusqlite::Error> for Fault {
    fn from(e: rusqlite::Error) -> Self {
        Self::internal(e)
    }
}

impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Self {
        Self::internal(e)
    }
}

impl From<mineru::error::Error> for Fault {
    fn from(e: mineru::error::Error) -> Self {
        let is_range = e.code == mineru::error::Code::PageRangeInvalid;
        Self { code: e.code.name().into(), message: e.message, param: is_range.then(|| "page_range".into()) }
    }
}

impl From<client::Failure> for Fault {
    fn from(e: client::Failure) -> Self {
        Self { code: e.code, message: e.message, param: e.param }
    }
}
