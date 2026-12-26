use axum::http::StatusCode;

use crate::support::{app, get};

const ROOM_IN_2027: &str = "AW1.120";
const ROOM_ONLY_BEFORE_2027: &str = "H.2214";
const ROOM_ONLY_BEFORE_2027_NAV_URL: &str = "https://nav.fosdem.org/l/h2214";

#[tokio::test]
async fn test_room_exists() {
    let reply = get(&app().await, &format!("/room/{ROOM_IN_2027}/")).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.text().contains(ROOM_IN_2027));
}

#[tokio::test]
async fn test_room_used_only_before_2027_exists() {
    let reply = get(&app().await, &format!("/room/{ROOM_ONLY_BEFORE_2027}/")).await;

    assert_eq!(reply.status, StatusCode::OK);
}

#[tokio::test]
async fn test_room_links_to_nav_fosdem() {
    let reply = get(&app().await, &format!("/room/{ROOM_ONLY_BEFORE_2027}/")).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply
            .text()
            .contains(&format!("href=\"{ROOM_ONLY_BEFORE_2027_NAV_URL}\""))
    );
}

#[tokio::test]
async fn test_unknown_room_answers_404() {
    let reply = get(&app().await, "/room/no-such-room/").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
