use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("No file found in upload")]
    NoFile,

    #[error("File too large (max 10 MB)")]
    FileTooLarge,

    #[error("Failed to read upload: {0}")]
    MultipartError(#[from] axum::extract::multipart::MultipartError),

    #[error("XML parse error: {0}")]
    XmlError(#[from] quick_xml::Error),

    #[error("Invalid attribute '{attr}' on <trkpt>: {reason}")]
    InvalidAttribute {
        attr: &'static str,
        reason: String,
    },

    #[error("GPX file contains no track points")]
    NoTrackPoints,

    #[error("Route requires at least 2 points for statistics")]
    InsufficientPoints,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::NoFile | AppError::FileTooLarge => StatusCode::BAD_REQUEST,
            AppError::MultipartError(_) => StatusCode::BAD_REQUEST,
            AppError::XmlError(_) | AppError::InvalidAttribute { .. } => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            AppError::NoTrackPoints | AppError::InsufficientPoints => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
        };
        let body = json!({ "error": self.to_string() });
        (status, axum::Json(body)).into_response()
    }
}