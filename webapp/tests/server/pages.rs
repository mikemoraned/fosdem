use axum::http::StatusCode;

use crate::support::{app, get};

const RANDOM_2027_HREF: &str = "href=\"/2027/random/\"";
const RANDOM_2027_INTRODUCTION_LINK: &str =
    "<a href=\"/2027/random/\">pick one at random</a>";

#[tokio::test]
async fn test_homepage_exists() {
    let reply = get(&app().await, "/").await;

    assert_eq!(reply.status, StatusCode::OK);
}

#[tokio::test]
async fn test_homepage_contains_expected_content() {
    let reply = get(&app().await, "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("<!DOCTYPE html>"), "doctype");
    assert!(body.contains("<title>FOSDEM 2027</title>"), "title");
    assert!(
        body.contains("href=\"https://fosdem.org/2027/\""),
        "2027 link"
    );
    assert!(
        body.contains(
            "All content such as talks and biographies is the sole responsibility of the speaker."
        ),
        "footer"
    );
}

#[tokio::test]
async fn test_homepage_introduction_links_to_a_random_pick() {
    let reply = get(&app().await, "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(RANDOM_2027_INTRODUCTION_LINK));
}

#[tokio::test]
async fn test_navbar_links_to_a_random_pick() {
    let reply = get(&app().await, "/blog/").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(RANDOM_2027_HREF));
}

fn assert_generic_timetable_content(body: &str) {
    assert!(body.contains("Saturday"));
    assert!(body.contains("Sunday"));
    assert!(body.contains("<table"));
    assert!(body.contains("Time"));
}

#[tokio::test]
async fn test_timetable_2025_exists() {
    let reply = get(&app().await, "/2025/timetable/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("2025"));
    assert_generic_timetable_content(&body);
}

#[tokio::test]
async fn test_timetable_2026_exists() {
    let reply = get(&app().await, "/2026/timetable/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("2026"));
    assert_generic_timetable_content(&body);
}

#[tokio::test]
async fn test_timetable_2027_exists() {
    let reply = get(&app().await, "/2027/timetable/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("2027"));
    assert_generic_timetable_content(&body);
}

#[tokio::test]
async fn test_next_redirects_to_current_year_timetable() {
    let reply = get(&app().await, "/next/").await;

    assert_eq!(reply.status, StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(reply.location(), "/2027/timetable/");
}

#[tokio::test]
async fn test_blog_list_exists() {
    let reply = get(&app().await, "/blog/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("Blog"));
    assert!(body.contains("Data Update"));
}

#[tokio::test]
async fn test_blog_post_exists() {
    let reply = get(&app().await, "/blog/2026-02-02/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("Data Update"));
    assert!(body.contains("Updated event data."));
}

#[tokio::test]
async fn test_blog_post_404_for_nonexistent() {
    let reply = get(&app().await, "/blog/1999-01-01/").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_rss_feed_exists() {
    let reply = get(&app().await, "/rss.xml").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains("<rss"));
    assert!(body.contains("FOSDEM 2027"));
    assert!(body.contains("Data Update"));
    assert!(body.contains("/blog/2026-02-02/"));
}
