pub fn haversine_distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    const R: f64 = 6_371_000.0; // metres
    let (lat1, lon1) = (a.0.to_radians(), a.1.to_radians());
    let (lat2, lon2) = (b.0.to_radians(), b.1.to_radians());
    let dlat = lat2 - lat1;
    let dlon = lon2 - lon1;
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    R * 2.0 * h.sqrt().asin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_distance_same_point() {
        let d = haversine_distance((40.7128, -74.0060), (40.7128, -74.0060));
        assert!((d).abs() < 1e-6);
    }

    #[test]
    fn known_short_distance() {
        // Two points ~55m apart in NYC
        let d = haversine_distance((40.7128, -74.0060), (40.7133, -74.0055));
        assert!(d > 30.0 && d < 100.0, "distance was {d}");
    }

    #[test]
    fn antipodal_points() {
        // NYC and approximate antipode
        let d = haversine_distance((40.7128, -74.0060), (-40.7128, 105.9940));
        assert!(d > 19_000_000.0 && d < 21_000_000.0, "distance was {d}");
    }
}