use crate::error::AppError;
use crate::gpx::parser::parse_gpx;
use crate::gpx::stats::{build_route_data, compute_stats};
use crate::models::UploadResponse;

pub async fn upload_gpx(
    mut multipart: axum::extract::Multipart,
) -> Result<axum::Json<UploadResponse>, AppError> {
    while let Some(field) = multipart.next_field().await? {
        if field.name() != Some("file") {
            continue;
        }

        let content_type = field.content_type().map(String::from);
        if let Some(ref ct) = content_type {
            if !ct.contains("gpx") && !ct.contains("xml") && !ct.contains("octet-stream") {
                tracing::warn!(content_type = %ct, "Unexpected content type for GPX upload");
            }
        }

        let bytes = field.bytes().await?;
        if bytes.len() > 10 * 1024 * 1024 {
            return Err(AppError::FileTooLarge);
        }

        let points = parse_gpx(&bytes)?;
        let stats = compute_stats(&points)?;
        let route = build_route_data(points);

        return Ok(axum::Json(UploadResponse { route, stats }));
    }

    Err(AppError::NoFile)
}