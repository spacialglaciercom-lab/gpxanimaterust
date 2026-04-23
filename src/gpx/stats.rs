use crate::error::AppError;
use crate::geo::haversine_distance;
use crate::models::{Coordinate, RouteData, RouteStats, TrackPoint};

/// Compute aggregate statistics from a slice of track points.
/// Returns `InsufficientPoints` if fewer than 2 points.
pub fn compute_stats(points: &[TrackPoint]) -> Result<RouteStats, AppError> {
    if points.len() < 2 {
        return Err(AppError::InsufficientPoints);
    }

    let point_count = points.len();
    let segment_count = point_count - 1;

    // Total distance via haversine
    let mut total_distance = 0.0;
    for i in 1..point_count {
        total_distance += haversine_distance(
            (points[i - 1].latitude, points[i - 1].longitude),
            (points[i].latitude, points[i].longitude),
        );
    }

    // Elevation gain/loss
    let mut elevation_gain = 0.0;
    let mut elevation_loss = 0.0;
    for i in 1..point_count {
        if let (Some(e1), Some(e2)) = (points[i - 1].elevation, points[i].elevation) {
            let diff = e2 - e1;
            if diff > 0.0 {
                elevation_gain += diff;
            } else {
                elevation_loss += diff.abs();
            }
        }
    }

    // Duration from timestamps
    let duration_hours = compute_duration(points);

    Ok(RouteStats {
        total_distance_km: (total_distance / 1000.0 * 100.0).round() / 100.0,
        total_distance_miles: (total_distance * 0.000621371 * 100.0).round() / 100.0,
        point_count,
        segment_count,
        elevation_gain: (elevation_gain * 100.0).round() / 100.0,
        elevation_loss: (elevation_loss * 100.0).round() / 100.0,
        duration_hours,
    })
}

/// Build the RouteData (coordinates + cumulative distances) from parsed points.
pub fn build_route_data(points: Vec<TrackPoint>) -> RouteData {
    let coordinates: Vec<Coordinate> = points
        .iter()
        .map(|p| Coordinate {
            latitude: p.latitude,
            longitude: p.longitude,
        })
        .collect();

    let mut distances = Vec::with_capacity(points.len());
    distances.push(0.0);
    let mut total = 0.0;
    for i in 1..points.len() {
        total += haversine_distance(
            (points[i - 1].latitude, points[i - 1].longitude),
            (points[i].latitude, points[i].longitude),
        );
        distances.push(total);
    }

    let point_count = coordinates.len();
    RouteData {
        total_distance: total,
        point_count,
        coordinates,
        distances,
    }
}

fn compute_duration(points: &[TrackPoint]) -> Option<f64> {
    let times: Vec<f64> = points.iter().filter_map(|p| p.time).collect();
    if times.len() < 2 {
        return None;
    }
    let min_t = times.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_t = times.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let diff = max_t - min_t;
    if diff <= 0.0 {
        return None;
    }
    Some((diff / 3600.0 * 100.0).round() / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_points(count: usize) -> Vec<TrackPoint> {
        (0..count)
            .map(|i| TrackPoint {
                latitude: 40.0 + i as f64 * 0.001,
                longitude: -74.0,
                elevation: None,
                time: None,
            })
            .collect()
    }

    #[test]
    fn insufficient_points() {
        let pts = vec![TrackPoint {
            latitude: 40.0,
            longitude: -74.0,
            elevation: None,
            time: None,
        }];
        assert!(matches!(
            compute_stats(&pts),
            Err(AppError::InsufficientPoints)
        ));
    }

    #[test]
    fn zero_elevation_when_none() {
        let pts = make_points(3);
        let stats = compute_stats(&pts).unwrap();
        assert_eq!(stats.elevation_gain, 0.0);
        assert_eq!(stats.elevation_loss, 0.0);
    }

    #[test]
    fn elevation_gain_and_loss() {
        let pts = vec![
            TrackPoint { latitude: 40.0, longitude: -74.0, elevation: Some(100.0), time: None },
            TrackPoint { latitude: 40.001, longitude: -73.999, elevation: Some(150.0), time: None },
            TrackPoint { latitude: 40.002, longitude: -73.998, elevation: Some(120.0), time: None },
        ];
        let stats = compute_stats(&pts).unwrap();
        assert_eq!(stats.elevation_gain, 50.0); // 150-100
        assert_eq!(stats.elevation_loss, 30.0); // |120-150|
    }

    #[test]
    fn km_and_miles_conversion() {
        // Use more points for a longer distance to reduce rounding effects
        let pts = make_points(10);
        let stats = compute_stats(&pts).unwrap();
        assert!(stats.total_distance_km > 0.0);
        assert!(stats.total_distance_miles > 0.0);
        // miles should be ~0.621371 * km
        let ratio = stats.total_distance_miles / stats.total_distance_km;
        assert!((ratio - 0.621371).abs() < 0.01, "ratio was {ratio}");
    }

    #[test]
    fn duration_none_when_no_timestamps() {
        let pts = make_points(3);
        let stats = compute_stats(&pts).unwrap();
        assert!(stats.duration_hours.is_none());
    }

    #[test]
    fn duration_with_timestamps() {
        let pts = vec![
            TrackPoint { latitude: 40.0, longitude: -74.0, elevation: None, time: Some(1709301000.0) }, // 2024-03-01 10:30:00
            TrackPoint { latitude: 40.001, longitude: -73.999, elevation: None, time: Some(1709301300.0) }, // +300s = 5 min
        ];
        let stats = compute_stats(&pts).unwrap();
        assert!(stats.duration_hours.is_some());
        let dur = stats.duration_hours.unwrap();
        assert!((dur - 0.08).abs() < 0.02, "duration was {dur}");
    }

    #[test]
    fn build_route_data_distances() {
        let pts = make_points(3);
        let route = build_route_data(pts);
        assert_eq!(route.point_count, 3);
        assert_eq!(route.coordinates.len(), 3);
        assert_eq!(route.distances.len(), 3);
        assert_eq!(route.distances[0], 0.0);
        assert!(route.distances[1] > 0.0);
        assert!(route.distances[2] > route.distances[1]);
        assert!((route.total_distance - route.distances[2]).abs() < 1e-6);
    }
}