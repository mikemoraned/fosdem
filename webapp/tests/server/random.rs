use axum::http::StatusCode;

use crate::support::{app, get};

const RANDOM_2026_PATH: &str = "/2026/random/";
const EVENT_2026_PATH_PREFIX: &str = "/2026/event/";
const YEAR_WITHOUT_EVENTS_RANDOM_PATH: &str = "/1999/random/";
const PICKS: usize = 20;

#[tokio::test]
async fn test_random_redirects_temporarily_to_an_event_of_that_year() {
    let app = app().await;
    let redirect = get(&app, RANDOM_2026_PATH).await;

    assert_eq!(redirect.status, StatusCode::TEMPORARY_REDIRECT);
    let event_in_year_id = redirect
        .location()
        .strip_prefix(EVENT_2026_PATH_PREFIX)
        .and_then(|rest| rest.strip_suffix('/'))
        .expect("an event path in 2026");
    assert!(event_in_year_id.parse::<u32>().is_ok());

    let reply = get(&app, redirect.location()).await;
    assert_eq!(reply.status, StatusCode::OK);
}

#[tokio::test]
async fn test_random_picks_only_from_that_year() {
    let app = app().await;
    for _ in 0..PICKS {
        let redirect = get(&app, RANDOM_2026_PATH).await;

        assert!(redirect.location().starts_with(EVENT_2026_PATH_PREFIX));
    }
}

#[tokio::test]
async fn test_random_in_a_year_without_events_is_not_found() {
    let reply = get(&app().await, YEAR_WITHOUT_EVENTS_RANDOM_PATH).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
