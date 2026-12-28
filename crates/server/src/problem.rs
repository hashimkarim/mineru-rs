//! Why a request was refused.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::http::json_response;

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

#[derive(Clone, Debug)]
pub struct Problem {
    pub status: StatusCode,
    pub detail: Detail,
}

pub type Result<T> = std::result::Result<T, Problem>;

impl Problem {
    pub fn new(status: u16, code: &str, message: impl Into<String>) -> Self {
        let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        Self { status, detail: Detail::new(code, message) }
    }

    /// The request is wrong.
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(400, "invalid_request", message)
    }

    /// Something in this server failed.
    pub fn internal(cause: impl std::fmt::Display) -> Self {
        pyext::log::Logger("mineru.server").error(&cause.to_string());
        Self::new(500, "internal_error", "Internal server error")
    }

    /// The path or the method is unknown. Such answers have another form.
    pub fn unknown(status: u16, message: &str) -> Self {
        Self::new(status, "", message)
    }

    pub fn at(mut self, param: impl Into<String>) -> Self {
        self.detail.param = Some(param.into());
        self
    }
}

impl From<std::io::Error> for Problem {
    fn from(e: std::io::Error) -> Self {
        Self::internal(e)
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        if self.detail.code.is_empty() {
            return json_response(self.status, &json!({"detail": self.detail.message}));
        }
        json_response(self.status, &json!({"error": self.detail}))
    }
}
