use serde::{Deserialize, Serialize};

/// One parsed point from a <trkpt> element.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackPoint {
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: Option<f64>,
    pub time: Option<f64>, // Unix timestamp seconds; None if <time> absent
}

/// Cumulative-distance array and metadata sent to the browser.
#[derive(Debug, Serialize)]
pub struct RouteData {
    pub coordinates: Vec<Coordinate>,
    pub distances: Vec<f64>,
    pub total_distance: f64,
    pub point_count: usize,
}

/// Thin coordinate type matching the JSON shape the JS already reads.
#[derive(Debug, Clone, Serialize)]
pub struct Coordinate {
    pub latitude: f64,
    pub longitude: f64,
}

/// Aggregate statistics returned alongside RouteData.
#[derive(Debug, Serialize)]
pub struct RouteStats {
    pub total_distance_km: f64,
    pub total_distance_miles: f64,
    pub point_count: usize,
    pub segment_count: usize,
    pub elevation_gain: f64,
    pub elevation_loss: f64,
    pub duration_hours: Option<f64>,
}

/// Top-level API response for POST /upload
#[derive(Debug, Serialize)]
pub struct UploadResponse {
    pub route: RouteData,
    pub stats: RouteStats,
}