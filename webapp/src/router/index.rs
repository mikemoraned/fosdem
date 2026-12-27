use askama::Template;
use axum::{extract::State, response::Html};
use shared::queryable::Queryable;
use shared::summary::{DataSummary, summarise};
use tracing::error;

use super::error::RouteError;
use crate::state::AppState;

const RECENT_POSTS_COUNT: usize = 3;

#[derive(Template, Debug)]
#[template(path = "index.html")]
struct IndexTemplate<'a> {
    current_fosdem: shared::model::CurrentFosdem,
    default_year: Option<u32>,
    recent_posts: Vec<&'a ::blog::Post>,
    summary: DataSummary,
}

#[tracing::instrument(skip(state))]
pub async fn index(State(state): State<AppState>) -> Result<Html<String>, RouteError> {
    let summary = state
        .queryable
        .load_all_events()
        .await
        .map(|events| summarise(&events))
        .unwrap_or_else(|e| {
            error!("Failed to load summary: {}", e);
            DataSummary {
                by_year: std::collections::BTreeMap::new(),
            }
        });
    let page = IndexTemplate {
        current_fosdem: state.current_fosdem.clone(),
        default_year: None,
        recent_posts: state.blog_index.recent_posts(RECENT_POSTS_COUNT),
        summary,
    };
    let html = page.render()?;
    Ok(Html(html))
}
