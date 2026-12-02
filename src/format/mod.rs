pub mod json;
pub mod lp_text;

use core::fmt;

#[derive(Debug)]
pub enum LpFormatError {
    InvalidHeader(String),
    InvalidBody(String),
    Json(serde_json::Error),
    UnsupportedSchemaVersion(u32),
}

impl fmt::Display for LpFormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHeader(msg) => write!(f, "invalid LabelPlus header: {msg}"),
            Self::InvalidBody(msg) => write!(f, "invalid LabelPlus body: {msg}"),
            Self::Json(err) => write!(f, "JSON error: {err}"),
            Self::UnsupportedSchemaVersion(v) => {
                write!(f, "unsupported SDK JSON schema_version: {v}")
            }
        }
    }
}

impl std::error::Error for LpFormatError {}

impl From<serde_json::Error> for LpFormatError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}
