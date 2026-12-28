use std::collections::BTreeSet;

use axum::{
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};
use axum_extra::{TypedHeader, headers};
use chrono::{DateTime, NaiveTime, Utc};
use shared::model::{Event, RoomId};
use shared::queryable::Queryable;
use sitemap_rs::jiff::{Timestamp, Zoned, tz::TimeZone};
use sitemap_rs::url::Url;
use sitemap_rs::url_error::UrlError;
use sitemap_rs::url_set::UrlSet;
use sitemap_rs::url_set_error::UrlSetError;
use thiserror::Error;

use super::base_url::base_url_from_host;
use super::error::RouteError;
use crate::state::AppState;

#[derive(Debug, Error)]
pub enum SitemapError {
    #[error("invalid base URL")]
    BaseUrl(#[from] url::ParseError),
    #[error("invalid sitemap URL")]
    Url(#[from] UrlError),
    #[error("invalid set of sitemap URLs")]
    UrlSet(#[from] UrlSetError),
    #[error("failed to convert a time for <lastmod>")]
    LastModified(#[from] sitemap_rs::jiff::Error),
    #[error("failed to write the sitemap")]
    Write(#[from] std::io::Error),
}

#[tracing::instrument(skip(state))]
pub async fn sitemap(
    TypedHeader(host): TypedHeader<headers::Host>,
    State(state): State<AppState>,
) -> Result<Response, RouteError> {
    let base_url = base_url_from_host(&host.to_string())?;
    let events = state
        .queryable
        .load_all_events()
        .await
        .map_err(RouteError::EventsLoadFailed)?;
    let xml = sitemap_xml(&base_url, &events, &state)?;
    Ok((
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        xml,
    )
        .into_response())
}

fn sitemap_xml(
    base_url: &str,
    events: &[Event],
    state: &AppState,
) -> Result<Vec<u8>, SitemapError> {
    let mut urls = vec![
        Url::builder(format!("{}/", base_url)).build()?,
        Url::builder(format!("{}/blog/", base_url)).build()?,
    ];
    for year in &state.current_fosdem.selectable_years {
        urls.push(Url::builder(format!("{}/{}/timetable/", base_url, year)).build()?);
    }

    let base = url::Url::parse(base_url)?;
    let rooms: BTreeSet<&RoomId> = events
        .iter()
        .filter(|event| event.year == state.current_fosdem.year)
        .map(|event| &event.room)
        .collect();
    for room in rooms {
        let mut room_url = base.clone();
        #[expect(
            clippy::unwrap_used,
            reason = "base URLs are http or https, which can always be a base"
        )]
        room_url
            .path_segments_mut()
            .unwrap()
            .extend(["room", &room.to_string(), ""]);
        urls.push(Url::builder(room_url.to_string()).build()?);
    }

    let events_last_modified = last_modified(state.current_fosdem.events_updated_at)?;
    for event in events {
        let mut builder = Url::builder(format!(
            "{}/{}/event/{}/",
            base_url,
            event.id.year(),
            event.id.event_in_year()
        ));
        if event.year == state.current_fosdem.year {
            builder.last_modified(events_last_modified.clone());
        }
        urls.push(builder.build()?);
    }

    for post in state.blog_index.all_posts() {
        let mut builder = Url::builder(format!("{}{}", base_url, post.url_path()));
        builder.last_modified(last_modified(post.date.and_time(NaiveTime::MIN).and_utc())?);
        urls.push(builder.build()?);
    }

    let mut xml = Vec::new();
    UrlSet::new(urls)?.write(&mut xml)?;
    Ok(xml)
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
