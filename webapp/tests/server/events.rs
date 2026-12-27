use axum::http::StatusCode;
use test_shared::{
    EVENT_ID_2025_BACKWARDS_COMPATIBLE_PATH, EVENT_ID_2025_CANONICAL_PATH,
    EVENT_ID_2025_CONTENT_SAMPLE, EVENT_ID_2026_CANONICAL_PATH, EVENT_ID_2026_CONTENT_SAMPLE,
};

use crate::support::{app, get, get_with_host};

const MISSING_EVENT_PATH: &str = "/2027/event/999999/";
const MISSING_EVENT_VIDEO_PATH: &str = "/2027/video/999999/";
const DISALLOWED_HOST: &str = "example.com";
const EVENT_ID_2025_NAV_URL: &str = "https://nav.fosdem.org/l/h2215";
const EVENT_SHARING_ITS_TITLE_PATH: &str = "/2027/event/13462/";
const EVENT_ID_2025_SOJOURNER_URL: &str =
    "https://fosdem.sojourner.rocks/2025/event/00ffeee9-43fd-56db-b9fb-d8ee5a0b93d2";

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
async fn test_event_links_to_its_room_on_nav_fosdem() {
    let reply = get(&app().await, EVENT_ID_2025_CANONICAL_PATH).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply
            .text()
            .contains(&format!("href=\"{EVENT_ID_2025_NAV_URL}\""))
    );
}

#[tokio::test]
async fn test_event_links_to_sojourner() {
    let reply = get(&app().await, EVENT_ID_2025_CANONICAL_PATH).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply
            .text()
            .contains(&format!("href=\"{EVENT_ID_2025_SOJOURNER_URL}\""))
    );
}

#[tokio::test]
async fn test_event_from_a_disallowed_host_answers_400() {
    let reply = get_with_host(&app().await, EVENT_ID_2025_CANONICAL_PATH, DISALLOWED_HOST).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_missing_event_answers_404() {
    let reply = get(&app().await, MISSING_EVENT_PATH).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_missing_event_video_answers_404() {
    let reply = get(&app().await, MISSING_EVENT_VIDEO_PATH).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_2026_content_in_canonical_place() {
    let reply = get(&app().await, EVENT_ID_2026_CANONICAL_PATH).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(EVENT_ID_2026_CONTENT_SAMPLE));
}

#[tokio::test]
async fn test_event_sharing_its_title_with_others_is_not_related_to_itself() {
    let reply = get(&app().await, EVENT_SHARING_ITS_TITLE_PATH).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        !reply
            .text()
            .contains(&format!("href=\"{EVENT_SHARING_ITS_TITLE_PATH}\""))
    );
}
