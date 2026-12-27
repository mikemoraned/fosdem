use axum::http::StatusCode;
use test_shared::{EVENT_ID_2025, EVENT_ID_2026, SEARCH_TERM, event_id_as_anchor_text};

use crate::support::{FailingQueryEmbedder, app, app_with, get};

async fn assert_any_year_search(path_and_query: &str) {
    let reply = get(&app().await, path_and_query).await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains(&event_id_as_anchor_text(EVENT_ID_2025)));
    assert!(body.contains(&event_id_as_anchor_text(EVENT_ID_2026)));
}

#[tokio::test]
async fn test_search_for_any_year_no_year_param_specified() {
    assert_any_year_search(&format!("/search?q={SEARCH_TERM}&limit=20")).await;
}

#[tokio::test]
async fn test_search_for_any_year_with_year_param_as_empty_string() {
    assert_any_year_search(&format!("/search?q={SEARCH_TERM}&limit=20&year=")).await;
}

#[tokio::test]
async fn test_search_for_2025_only() {
    let reply = get(
        &app().await,
        &format!("/search?q={SEARCH_TERM}&limit=20&year=2025"),
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.text();
    assert!(body.contains(&event_id_as_anchor_text(EVENT_ID_2025)));
    assert!(!body.contains(&event_id_as_anchor_text(EVENT_ID_2026)));
}

#[tokio::test]
async fn test_failed_search_answers_500() {
    let reply = get(
        &app_with(Box::new(FailingQueryEmbedder)).await,
        &format!("/search?q={SEARCH_TERM}&limit=20"),
    )
    .await;

    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn test_search_for_unselectable_year_is_rejected() {
    let reply = get(
        &app().await,
        &format!("/search?q={SEARCH_TERM}&limit=20&year=2023"),
    )
    .await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
}
