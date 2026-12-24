use axum::http::StatusCode;
use test_shared::{
    EVENT_ID_2025_BACKWARDS_COMPATIBLE_PATH, EVENT_ID_2025_CANONICAL_PATH,
    EVENT_ID_2025_CONTENT_SAMPLE, EVENT_ID_2026_CANONICAL_PATH, EVENT_ID_2026_CONTENT_SAMPLE,
};

use crate::support::{app, get};

#[tokio::test]
async fn test_2025_content_in_backwards_compatible_place() {
    let app = app().await;
    let redirect = get(&app, EVENT_ID_2025_BACKWARDS_COMPATIBLE_PATH).await;
    let reply = get(&app, redirect.location()).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(EVENT_ID_2025_CONTENT_SAMPLE));
}

#[tokio::test]
async fn test_2025_content_in_canonical_place() {
    let reply = get(&app().await, EVENT_ID_2025_CANONICAL_PATH).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(EVENT_ID_2025_CONTENT_SAMPLE));
}

#[tokio::test]
async fn test_2025_backwards_compatible_place_permanently_redirects_to_canonical_place() {
    let reply = get(&app().await, EVENT_ID_2025_BACKWARDS_COMPATIBLE_PATH).await;

    assert_eq!(reply.status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(reply.location(), EVENT_ID_2025_CANONICAL_PATH);
}

#[tokio::test]
async fn test_event_has_canonical_link() {
    let reply = get(&app().await, EVENT_ID_2025_CANONICAL_PATH).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(&format!(
        "<link rel=\"canonical\" href=\"http://localhost{EVENT_ID_2025_CANONICAL_PATH}\">"
    )));
}

#[tokio::test]
async fn test_2026_content_in_canonical_place() {
    let reply = get(&app().await, EVENT_ID_2026_CANONICAL_PATH).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(EVENT_ID_2026_CONTENT_SAMPLE));
}
