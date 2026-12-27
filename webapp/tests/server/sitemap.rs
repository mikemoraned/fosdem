use axum::http::StatusCode;

use crate::support::{app, get};

const RANDOM_PATH_FRAGMENT: &str = "/random/";
const DISALLOW_RANDOM: &str = "Disallow: /*/random/";

#[tokio::test]
async fn test_sitemap_exists() {
    let reply = get(&app().await, "/sitemap.xml").await;

    assert_eq!(reply.status, StatusCode::OK);
}

#[tokio::test]
async fn test_sitemap_contains_pages_beyond_events() {
    let reply = get(&app().await, "/sitemap.xml").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("<loc>http://localhost/</loc>"));
    assert!(body.contains("<loc>http://localhost/blog/</loc>"));
    assert!(body.contains("<loc>http://localhost/2027/timetable/</loc>"));
    assert!(body.contains("<loc>http://localhost/room/"));
}

#[tokio::test]
async fn test_robots_txt_points_to_sitemap() {
    let reply = get(&app().await, "/robots.txt").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply
            .text()
            .contains("Sitemap: http://localhost/sitemap.xml")
    );
}

#[tokio::test]
async fn test_robots_txt_disallows_random() {
    let reply = get(&app().await, "/robots.txt").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(DISALLOW_RANDOM));
}

#[tokio::test]
async fn test_sitemap_holds_no_random_url() {
    let reply = get(&app().await, "/sitemap.xml").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(!reply.text().contains(RANDOM_PATH_FRAGMENT));
}
