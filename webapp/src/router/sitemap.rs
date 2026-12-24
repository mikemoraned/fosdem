use std::collections::BTreeSet;

use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use axum_extra::{headers, TypedHeader};
use chrono::{DateTime, NaiveTime, Utc};
use shared::queryable::Queryable;
use sitemap_rs::jiff::{tz::TimeZone, Timestamp, Zoned};
use sitemap_rs::url::Url;
use sitemap_rs::url_set::UrlSet;

use super::base_url::base_url_from_host;
use crate::state::AppState;

#[tracing::instrument(skip(state))]
pub async fn sitemap(
    TypedHeader(host): TypedHeader<headers::Host>,
    State(state): State<AppState>,
) -> Response {
    let base_url = if let Ok(url) = base_url_from_host(&host.to_string()) {
        url
    } else {
        return (StatusCode::BAD_REQUEST, "Invalid host").into_response();
    };
    let events = match state.queryable.load_all_events().await {
        Ok(events) => events,
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to load events").into_response()
        }
    };
    let mut page_urls = vec![
        Url::builder(format!("{}/", base_url)).build().unwrap(),
        Url::builder(format!("{}/blog/", base_url)).build().unwrap(),
    ];
    for year in &state.current_fosdem.selectable_years {
        page_urls.push(
            Url::builder(format!("{}/{}/timetable/", base_url, year))
                .build()
                .unwrap(),
        );
    }

    let rooms: BTreeSet<&str> = events
        .iter()
        .filter(|event| event.year == state.current_fosdem.year)
        .map(|event| event.room.as_str())
        .collect();
    for room in rooms {
        let mut room_url = match url::Url::parse(&base_url) {
            Ok(url) => url,
            Err(_) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, "Invalid base url").into_response()
            }
        };
        room_url
            .path_segments_mut()
            .unwrap()
            .extend(["room", room, ""]);
        page_urls.push(Url::builder(room_url.to_string()).build().unwrap());
    }

    let events_last_modified = match last_modified(state.current_fosdem.events_updated_at) {
        Ok(last_modified) => last_modified,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to convert the events' update time",
            )
                .into_response()
        }
    };
    let event_urls = events.into_iter().map(|event| {
        let mut builder = Url::builder(format!(
            "{}/{}/event/{}/",
            base_url,
            event.id.year(),
            event.id.event_in_year()
        ));
        if event.year == state.current_fosdem.year {
            builder.last_modified(events_last_modified.clone());
        }
        builder.build().unwrap()
    });

    let mut blog_urls = vec![];
    for post in state.blog_index.all_posts() {
        let post_last_modified = match last_modified(post.date.and_time(NaiveTime::MIN).and_utc()) {
            Ok(last_modified) => last_modified,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Failed to convert a blog post's date",
                )
                    .into_response()
            }
        };
        let mut builder = Url::builder(format!("{}{}", base_url, post.url_path()));
        builder.last_modified(post_last_modified);
        blog_urls.push(builder.build().unwrap());
    }

    let urls: Vec<Url> = page_urls
        .into_iter()
        .chain(event_urls)
        .chain(blog_urls)
        .collect();

    let url_set = match UrlSet::new(urls) {
        Ok(set) => set,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create sitemap",
            )
                .into_response()
        }
    };

    let mut buf = Vec::new();
    if url_set.write(&mut buf).is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to write sitemap").into_response();
    }

    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        buf,
    )
        .into_response()
}

fn last_modified(at: DateTime<Utc>) -> Result<Zoned, sitemap_rs::jiff::Error> {
    Ok(Timestamp::from_second(at.timestamp())?.to_zoned(TimeZone::UTC))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_last_modified_keeps_the_time() {
        let at: DateTime<Utc> = "2026-12-24T20:58:56Z".parse().unwrap();

        assert_eq!(
            last_modified(at).unwrap().to_string(),
            "2026-12-24T20:58:56+00:00[UTC]"
        );
    }

    #[test]
    fn test_last_modified_refuses_a_time_beyond_jiff_range() {
        assert!(last_modified(DateTime::<Utc>::MAX_UTC).is_err());
    }
}
