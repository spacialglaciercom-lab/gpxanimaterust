use crate::error::AppError;
use crate::models::TrackPoint;
use quick_xml::events::Event;
use quick_xml::Reader;

/// Parse GPX XML bytes into a flat list of track points.
/// Concatenates all <trkseg> segments within all <trk> elements.
pub fn parse_gpx(bytes: &[u8]) -> Result<Vec<TrackPoint>, AppError> {
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(true);

    let mut points = Vec::new();

    // State machine
    let mut inside_trkpt = false;
    let mut current_lat: Option<f64> = None;
    let mut current_lon: Option<f64> = None;
    let mut current_ele: Option<f64> = None;
    let mut current_time: Option<f64> = None;
    let mut inside_ele = false;
    let mut inside_time = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                match e.local_name().as_ref() {
                    b"trkpt" => {
                        // Extract lat/lon attributes
                        for attr in e.attributes().flatten() {
                            match attr.key.as_ref() {
                                b"lat" => {
                                    let val =
                                        String::from_utf8_lossy(&attr.value).parse::<f64>();
                                    match val {
                                        Ok(v) => current_lat = Some(v),
                                        Err(_) => {
                                            return Err(AppError::InvalidAttribute {
                                                attr: "lat",
                                                reason: "not a valid float".into(),
                                            })
                                        }
                                    }
                                }
                                b"lon" => {
                                    let val =
                                        String::from_utf8_lossy(&attr.value).parse::<f64>();
                                    match val {
                                        Ok(v) => current_lon = Some(v),
                                        Err(_) => {
                                            return Err(AppError::InvalidAttribute {
                                                attr: "lon",
                                                reason: "not a valid float".into(),
                                            })
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        inside_trkpt = true;
                        current_ele = None;
                        current_time = None;
                    }
                    b"ele" if inside_trkpt => {
                        inside_ele = true;
                    }
                    b"time" if inside_trkpt => {
                        inside_time = true;
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(ref e)) => {
                if inside_ele {
                    let text = String::from_utf8_lossy(e.as_ref());
                    current_ele = Some(
                        text.parse::<f64>()
                            .map_err(|_| AppError::InvalidAttribute {
                                attr: "ele",
                                reason: format!("not a valid float: {text}"),
                            })?,
                    );
                } else if inside_time {
                    let text = String::from_utf8_lossy(e.as_ref());
                    current_time = parse_iso8601(&text);
                }
            }
            Ok(Event::End(ref e)) => match e.local_name().as_ref() {
                b"trkpt" => {
                    let lat = current_lat.ok_or(AppError::InvalidAttribute {
                        attr: "lat",
                        reason: "missing on <trkpt>".into(),
                    })?;
                    let lon = current_lon.ok_or(AppError::InvalidAttribute {
                        attr: "lon",
                        reason: "missing on <trkpt>".into(),
                    })?;
                    points.push(TrackPoint {
                        latitude: lat,
                        longitude: lon,
                        elevation: current_ele,
                        time: current_time,
                    });
                    inside_trkpt = false;
                    current_lat = None;
                    current_lon = None;
                }
                b"ele" => inside_ele = false,
                b"time" => inside_time = false,
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(e) => return Err(AppError::XmlError(e)),
            _ => {}
        }
    }

    if points.is_empty() {
        return Err(AppError::NoTrackPoints);
    }

    Ok(points)
}

/// Minimal ISO 8601 parser: handles `YYYY-MM-DDTHH:MM:SSZ` and
/// `YYYY-MM-DDTHH:MM:SS+HH:MM` patterns. Returns Unix timestamp as f64 seconds.
fn parse_iso8601(s: &str) -> Option<f64> {
    let s = s.trim();
    // Try to parse the date-time portion
    // Format: YYYY-MM-DDTHH:MM:SS followed by Z or timezone offset
    let datetime_part = s.strip_suffix('Z').unwrap_or(s);
    // Strip timezone offset like +00:00
    let datetime_part = if let Some(idx) = datetime_part.rfind('+') {
        &datetime_part[..idx]
    } else if let Some(idx) = datetime_part.rfind('-') {
        // Be careful: the date has dashes too. Only consider this a TZ offset
        // if it appears after the 'T' separator.
        if datetime_part.contains('T') {
            let t_idx = datetime_part.find('T').unwrap();
            if idx > t_idx {
                &datetime_part[..idx]
            } else {
                datetime_part
            }
        } else {
            datetime_part
        }
    } else {
        datetime_part
    };

    // Parse YYYY-MM-DDTHH:MM:SS
    let parts: Vec<&str> = datetime_part.split('T').collect();
    if parts.len() != 2 {
        return None;
    }
    let date_parts: Vec<u32> = parts[0].split('-').filter_map(|p| p.parse().ok()).collect();
    let time_parts: Vec<u32> = parts[1].split(':').filter_map(|p| p.parse().ok()).collect();

    if date_parts.len() != 3 || time_parts.len() < 2 {
        return None;
    }

    let year = date_parts[0] as i32;
    let month = date_parts[1];
    let day = date_parts[2];
    let hour = time_parts[0];
    let minute = time_parts[1];
    let second = if time_parts.len() > 2 {
        time_parts[2]
    } else {
        0
    };

    // Convert to Unix timestamp (simplified, no leap seconds)
    unix_timestamp(year, month, day, hour, minute, second)
}

fn unix_timestamp(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Option<f64> {
    // Days from epoch (1970-01-01)
    let mut days = 0i64;
    // Add days for complete years
    for y in 1970..year {
        days += if is_leap_year(y) { 366 } else { 365 };
    }
    // Add days for complete months in this year
    let month_days = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for m in 1..month {
        days += month_days[m as usize] as i64;
        if m == 2 && is_leap_year(year) {
            days += 1;
        }
    }
    days += day as i64 - 1;
    let seconds = days * 86400 + hour as i64 * 3600 + minute as i64 * 60 + second as i64;
    Some(seconds as f64)
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_test_route() {
        let gpx = include_bytes!("../../test-route.gpx");
        let points = parse_gpx(gpx).unwrap();
        assert_eq!(points.len(), 25);
        assert_eq!(points[0].latitude, 40.7128);
        assert_eq!(points[0].longitude, -74.006);
        assert!(points[0].elevation.is_none());
        assert!(points[0].time.is_none());
    }

    #[test]
    fn parse_with_elevation_and_time() {
        let gpx = r#"<?xml version="1.0" encoding="UTF-8"?>
        <gpx version="1.1">
          <trk>
            <trkseg>
              <trkpt lat="40.0" lon="-74.0"><ele>100.5</ele><time>2024-03-01T10:30:00Z</time></trkpt>
              <trkpt lat="40.001" lon="-73.999"><ele>110.0</ele><time>2024-03-01T10:35:00Z</time></trkpt>
            </trkseg>
          </trk>
        </gpx>"#;
        let points = parse_gpx(gpx.as_bytes()).unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].elevation, Some(100.5));
        assert_eq!(points[1].elevation, Some(110.0));
        assert!(points[0].time.is_some());
        assert!(points[1].time.is_some());
    }

    #[test]
    fn parse_multiple_segments() {
        let gpx = r#"<?xml version="1.0" encoding="UTF-8"?>
        <gpx version="1.1">
          <trk>
            <trkseg>
              <trkpt lat="40.0" lon="-74.0"></trkpt>
              <trkpt lat="40.001" lon="-73.999"></trkpt>
            </trkseg>
            <trkseg>
              <trkpt lat="40.002" lon="-73.998"></trkpt>
              <trkpt lat="40.003" lon="-73.997"></trkpt>
            </trkseg>
          </trk>
        </gpx>"#;
        let points = parse_gpx(gpx.as_bytes()).unwrap();
        assert_eq!(points.len(), 4);
    }

    #[test]
    fn parse_empty_track_returns_error() {
        let gpx = r#"<?xml version="1.0" encoding="UTF-8"?>
        <gpx version="1.1">
          <trk><trkseg></trkseg></trk>
        </gpx>"#;
        let result = parse_gpx(gpx.as_bytes());
        assert!(matches!(result, Err(AppError::NoTrackPoints)));
    }

    #[test]
    fn parse_malformed_xml_returns_error() {
        let result = parse_gpx(b"<not valid xml");
        assert!(result.is_err());
    }

    #[test]
    fn parse_missing_lat_attribute() {
        let gpx = r#"<?xml version="1.0" encoding="UTF-8"?>
        <gpx version="1.1">
          <trk><trkseg><trkpt lon="-74.0"></trkpt></trkseg></trk>
        </gpx>"#;
        let result = parse_gpx(gpx.as_bytes());
        assert!(matches!(result, Err(AppError::InvalidAttribute { attr: "lat", .. })));
    }

    #[test]
    fn test_parse_iso8601() {
        // UTC
        let ts = parse_iso8601("2024-03-01T10:30:00Z").unwrap();
        assert!(ts > 0.0);

        // Without Z
        let ts2 = parse_iso8601("2024-03-01T10:30:00").unwrap();
        assert_eq!(ts, ts2);
    }
}