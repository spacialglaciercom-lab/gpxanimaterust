use axum_test::TestServer;
use axum_test::multipart::{MultipartForm, Part};
use gpxanimate::routes::build_router;

fn test_gpx() -> &'static [u8] {
    include_bytes!("../test-route.gpx")
}

fn gpx_with_elevation_and_time() -> &'static [u8] {
    b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gpx version=\"1.1\">\n  <trk>\n    <trkseg>\n      <trkpt lat=\"40.0\" lon=\"-74.0\"><ele>100.0</ele><time>2024-03-01T10:00:00Z</time></trkpt>\n      <trkpt lat=\"40.001\" lon=\"-73.999\"><ele>150.0</ele><time>2024-03-01T10:30:00Z</time></trkpt>\n      <trkpt lat=\"40.002\" lon=\"-73.998\"><ele>120.0</ele><time>2024-03-01T11:00:00Z</time></trkpt>\n    </trkseg>\n  </trk>\n</gpx>"
}

#[tokio::test]
async fn upload_valid_gpx_returns_200_with_route_data() {
    let server = TestServer::new(build_router());
    let gpx = test_gpx();

    let form = MultipartForm::new()
        .add_part("file", Part::bytes(gpx).file_name("test-route.gpx").mime_type("application/gpx+xml"));

    let response = server
        .post("/upload")
        .multipart(form)
        .await;

    response.assert_status_ok();

    let body: serde_json::Value = response.json();
    assert_eq!(body["route"]["point_count"], 25);
    assert!(body["route"]["total_distance"].as_f64().unwrap() > 0.0);
    assert!(body["stats"]["total_distance_km"].as_f64().unwrap() > 0.0);
    assert!(body["stats"]["total_distance_miles"].as_f64().unwrap() > 0.0);
    assert_eq!(body["stats"]["point_count"], 25);
    assert_eq!(body["stats"]["segment_count"], 24);
}

#[tokio::test]
async fn upload_gpx_with_elevation_and_time() {
    let server = TestServer::new(build_router());
    let gpx = gpx_with_elevation_and_time();

    let form = MultipartForm::new()
        .add_part("file", Part::bytes(gpx).file_name("route.gpx").mime_type("application/gpx+xml"));

    let response = server
        .post("/upload")
        .multipart(form)
        .await;

    response.assert_status_ok();

    let body: serde_json::Value = response.json();
    assert_eq!(body["stats"]["point_count"], 3);
    assert_eq!(body["stats"]["elevation_gain"], 50.0);
    assert_eq!(body["stats"]["elevation_loss"], 30.0);
    assert!(body["stats"]["duration_hours"].is_number());
}

#[tokio::test]
async fn upload_no_file_returns_400() {
    let server = TestServer::new(build_router());

    let form = MultipartForm::new()
        .add_text("notfile", "hello");

    let response = server
        .post("/upload")
        .multipart(form)
        .await;

    response.assert_status_bad_request();

    let body: serde_json::Value = response.json();
    assert!(body["error"].as_str().unwrap().contains("No file"));
}

#[tokio::test]
async fn upload_malformed_xml_returns_422() {
    let server = TestServer::new(build_router());

    let form = MultipartForm::new()
        .add_part("file", Part::bytes(&b"<not valid xml"[..]).file_name("bad.gpx").mime_type("application/gpx+xml"));

    let response = server
        .post("/upload")
        .multipart(form)
        .await;

    response.assert_status_unprocessable_entity();
}

#[tokio::test]
async fn upload_empty_track_returns_422() {
    let gpx = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.1">
  <trk><trkseg></trkseg></trk>
</gpx>"#;

    let server = TestServer::new(build_router());

    let form = MultipartForm::new()
        .add_part("file", Part::bytes(gpx.as_bytes()).file_name("empty.gpx").mime_type("application/gpx+xml"));

    let response = server
        .post("/upload")
        .multipart(form)
        .await;

    response.assert_status_unprocessable_entity();

    let body: serde_json::Value = response.json();
    assert!(body["error"].as_str().unwrap().contains("no track points"));
}

#[tokio::test]
async fn upload_single_point_returns_422() {
    let gpx = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.1">
  <trk><trkseg><trkpt lat="40.0" lon="-74.0"></trkpt></trkseg></trk>
</gpx>"#;

    let server = TestServer::new(build_router());

    let form = MultipartForm::new()
        .add_part("file", Part::bytes(gpx.as_bytes()).file_name("one.gpx").mime_type("application/gpx+xml"));

    let response = server
        .post("/upload")
        .multipart(form)
        .await;

    response.assert_status_unprocessable_entity();

    let body: serde_json::Value = response.json();
    assert!(body["error"].as_str().unwrap().contains("at least 2 points"));
}

#[tokio::test]
async fn get_index_returns_200() {
    let server = TestServer::new(build_router());

    let response = server.get("/").await;
    response.assert_status_ok();
}

#[tokio::test]
async fn get_app_js_returns_200() {
    let server = TestServer::new(build_router());

    let response = server.get("/app.js").await;
    response.assert_status_ok();
}