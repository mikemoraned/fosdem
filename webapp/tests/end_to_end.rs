#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test reports failure by panicking"
)]

use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use test_shared::{
    EVENT_ID_2025, EVENT_ID_2026, EVENT_ID_2026_CANONICAL_PATH, EVENT_ID_2026_CONTENT_SAMPLE,
    SEARCH_TERM, event_id_as_anchor_text,
};

fn base_url() -> String {
    std::env::var("TEST_BASE_URL").expect("TEST_BASE_URL must be set")
}

fn get(path: &str) -> Response {
    Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("an HTTP client")
        .get(format!("{}{}", base_url(), path))
        .send()
        .expect("a response")
}

#[test]
fn test_homepage_exists_end_to_end() {
    assert_eq!(get("/").status(), StatusCode::OK);
}

#[test]
fn test_health_endpoint_end_to_end() {
    assert_eq!(get("/health").status(), StatusCode::NO_CONTENT);
}

#[test]
fn test_2026_content_in_canonical_place_end_to_end() {
    let response = get(EVENT_ID_2026_CANONICAL_PATH);

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .text()
            .expect("a body")
            .contains(EVENT_ID_2026_CONTENT_SAMPLE)
    );
}

#[test]
fn test_sitemap_lists_the_homepage_end_to_end() {
    let response = get("/sitemap.xml");

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .text()
            .expect("a body")
            .contains(&format!("<loc>{}/</loc>", base_url()))
    );
}

#[test]
fn test_robots_txt_points_to_sitemap_end_to_end() {
    let response = get("/robots.txt");

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .text()
            .expect("a body")
            .contains(&format!("Sitemap: {}/sitemap.xml", base_url()))
    );
}

#[test]
fn test_search_for_any_year_end_to_end() {
    let response = get(&format!("/search?q={SEARCH_TERM}&limit=20"));

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.text().expect("a body");
    assert!(body.contains(&event_id_as_anchor_text(EVENT_ID_2025)));
    assert!(body.contains(&event_id_as_anchor_text(EVENT_ID_2026)));
}

#[test]
fn test_random_leads_to_an_event_end_to_end() {
    let response = get("/2026/random/");

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.url().path().starts_with("/2026/event/"));
}
