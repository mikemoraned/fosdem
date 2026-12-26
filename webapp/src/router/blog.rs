use askama::Template;
use axum::{
    extract::{Path, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
};
use axum_extra::{TypedHeader, headers};
use chrono::NaiveTime;

use super::base_url::base_url_from_host;
use super::error::RouteError;
use crate::state::AppState;

const NOON: NaiveTime = NaiveTime::from_hms_opt(12, 0, 0).expect("12:00:00 is a valid time");

#[derive(Template, Debug)]
#[template(path = "blog_list.html")]
struct BlogListTemplate<'a> {
    current_fosdem: shared::model::CurrentFosdem,
    posts: &'a [::blog::Post],
}

#[derive(Template, Debug)]
#[template(path = "blog_post.html")]
struct BlogPostTemplate<'a> {
    current_fosdem: shared::model::CurrentFosdem,
    post: &'a ::blog::Post,
}

#[tracing::instrument(skip(state))]
pub async fn blog_list(State(state): State<AppState>) -> Result<Html<String>, RouteError> {
    let page = BlogListTemplate {
        current_fosdem: state.current_fosdem.clone(),
        posts: state.blog_index.all_posts(),
    };
    Ok(Html(page.render()?))
}

#[tracing::instrument(skip(state))]
pub async fn blog_post(
    Path(date): Path<String>,
    State(state): State<AppState>,
) -> Result<Response, RouteError> {
    match state.blog_index.find_by_slug(&date) {
        Some(post) => {
            let page = BlogPostTemplate {
                current_fosdem: state.current_fosdem.clone(),
                post,
            };
            Ok(Html(page.render()?).into_response())
        }
        None => Ok((StatusCode::NOT_FOUND, "Post not found").into_response()),
    }
}

#[tracing::instrument(skip(state))]
pub async fn rss_feed(
    TypedHeader(host): TypedHeader<headers::Host>,
    State(state): State<AppState>,
) -> Response {
    let base_url = if let Ok(url) = base_url_from_host(&host.to_string()) {
        url
    } else {
        return (StatusCode::BAD_REQUEST, "Invalid host").into_response();
    };

    let mut channel = rss::ChannelBuilder::default()
        .title(format!("FOSDEM {}", state.current_fosdem.year))
        .link(format!("{}/blog/", base_url))
        .description("Updates on fosdem.houseofmoran.io")
        .build();

    let items: Vec<rss::Item> = state
        .blog_index
        .all_posts()
        .iter()
        .map(|post| {
            rss::ItemBuilder::default()
                .title(Some(post.title.clone()))
                .link(Some(format!("{}{}", base_url, post.url_path())))
                .pub_date(Some(post.date.and_time(NOON).and_utc().to_rfc2822()))
                .content(Some(post.content_html.clone()))
                .build()
        })
        .collect();

    channel.set_items(items);

    let xml = channel.to_string();

    (
        [(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")],
        xml,
    )
        .into_response()
}
