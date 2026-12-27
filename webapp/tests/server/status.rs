use axum::http::StatusCode;

use crate::support::{app, get};

#[tokio::test]
async fn test_health_endpoint() {
    let reply = get(&app().await, "/health").await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn test_404_for_nonexistent_route() {
    let reply = get(&app().await, "/this-route-should-not-exist-12345").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
