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

Upload a GPX file as multipart form data (field name: `file`).

**Response** (200 OK):

```json
{
  "route": {
    "coordinates": [{"latitude": 40.7128, "longitude": -74.006}],
    "distances": [0.0, 55.3],
    "total_distance": 1668.5,
    "point_count": 25
  },
  "stats": {
    "total_distance_km": 1.67,
    "total_distance_miles": 1.04,
    "point_count": 25,
    "segment_count": 24,
    "elevation_gain": 0.0,
    "elevation_loss": 0.0,
    "duration_hours": null
  }
}
```

**Error responses:**

| Status | Condition |
|--------|-----------|
| 400 | No file uploaded, file too large (>10 MB), or multipart error |
| 422 | Invalid XML, missing lat/lon attributes, no track points, or fewer than 2 points |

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