# gpxanimate

A GPX route animator web server built with Rust and Axum. Upload a GPX file and get an animated Leaflet map visualization of your route.

## Features

- Parse GPX files with track points, elevation, and timestamps
- Haversine-based distance calculation (km and miles)
- Elevation gain/loss statistics
- Duration calculation from timestamps
- Animated route playback on a Leaflet map with play/pause/reset/seek controls
- Adjustable playback speed (0.5x to 8x)
- Two-polyline visualization (completed in red, pending in yellow)
- 10 MB upload limit with middleware-enforced body size

## Quick Start

```bash
# Build and run
cargo run --release

# Or install from crates.io
cargo install gpxanimate
gpxanimate
```

The server starts on port 8080 by default. Set the `PORT` environment variable to change it:

```bash
PORT=3000 gpxanimate
```

Open `http://localhost:8080` in a browser, upload a `.gpx` file, and watch your route animate.

## API

### `POST /upload`

Upload a GPX file as multipart form data to parse and animate a route.

**Request:**
- Content-Type: `multipart/form-data`
- Field name: `file` (required)
- Maximum file size: 10 MB
- Accepted format: GPX (`.gpx`) files with track points, optional elevation (`<ele>`) and timestamps (`<time>`)

**Upload a GPX file:**

```bash
curl -X POST -F "file=@route.gpx" http://localhost:8080/upload
```

**Response** (200 OK):

```json
{
  "route": {
    "coordinates": [
      {"latitude": 40.7128, "longitude": -74.0060},
      {"latitude": 40.7135, "longitude": -74.0070}
    ],
    "distances": [0.0, 0.118],
    "total_distance": 1668.5,
    "point_count": 25
  },
  "stats": {
    "total_distance_km": 1.67,
    "total_distance_miles": 1.04,
    "point_count": 25,
    "segment_count": 24,
    "elevation_gain": 45.2,
    "elevation_loss": 23.5,
    "duration_hours": 0.75
  }
}
```

**Response Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `route.coordinates` | Array | Array of `{latitude, longitude}` objects representing track points |
| `route.distances` | Array | Cumulative distances in meters from the start of the route |
| `route.total_distance` | Number | Total route distance in meters |
| `route.point_count` | Number | Number of track points in the route |
| `stats.total_distance_km` | Number | Total distance in kilometers (rounded to 2 decimals) |
| `stats.total_distance_miles` | Number | Total distance in miles (rounded to 2 decimals) |
| `stats.point_count` | Number | Number of track points |
| `stats.segment_count` | Number | Number of segments (point_count - 1) |
| `stats.elevation_gain` | Number | Total elevation gain in meters (requires `<ele>` in GPX; null if not available) |
| `stats.elevation_loss` | Number | Total elevation loss in meters (requires `<ele>` in GPX; null if not available) |
| `stats.duration_hours` | Number \| null | Total route duration in hours (requires `<time>` in GPX; null if fewer than 2 timestamps) |

**Example with a real GPX file:**

```bash
# Using the included test file
curl -X POST -F "file=@test-route.gpx" http://localhost:8080/upload | jq
```

**Error Responses:**

| Status | Error Type | Condition |
|--------|-----------|-----------|
| 400 | `NoFile` | No file was uploaded |
| 400 | `FileTooLarge` | File exceeds 10 MB limit |
| 400 | `MultipartError` | Invalid multipart form data |
| 422 | `XmlError` | GPX file is not valid XML |
| 422 | `InvalidAttribute` | Missing or invalid `lat`/`lon` attributes on track points |
| 422 | `NoTrackPoints` | GPX file contains no track points (`<trkpt>` elements) |
| 422 | `InsufficientPoints` | Route has fewer than 2 track points (need at least 2 to calculate distance) |

**Example error response (422):**

```bash
curl -X POST -F "file=@malformed.gpx" http://localhost:8080/upload
```

```json
{
  "error": "InsufficientPoints"
}
```

### `GET /` (Static Files)

Serves the web UI and static assets.

**Get the main page:**

```bash
curl http://localhost:8080/
# Returns index.html (HTML document with embedded Leaflet map)
```

**Get JavaScript:**

```bash
curl http://localhost:8080/app.js
# Returns app.js (animation and UI logic)
```

All files in the `static/` directory are served with CORS headers enabled.

## Development

```bash
# Run tests (unit + integration)
cargo test

# Run with debug logging
RUST_LOG=debug cargo run

# Build release binary
cargo build --release
```

## Architecture

```
src/
  main.rs          # Entry point, TCP listener, tracing init
  lib.rs           # Public module re-exports
  error.rs         # AppError enum with IntoResponse
  models.rs        # TrackPoint, RouteData, RouteStats, UploadResponse
  geo.rs           # Haversine distance calculation
  gpx/
    mod.rs         # Module re-exports
    parser.rs      # SAX-like GPX parser (quick-xml)
    stats.rs       # Route statistics computation
  routes/
    mod.rs          # Router builder with middleware layers
    upload.rs       # POST /upload handler
static/
  index.html       # SPA shell with Leaflet map
  app.js           # Frontend animation logic
tests/
  integration.rs   # HTTP integration tests (axum-test)
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.