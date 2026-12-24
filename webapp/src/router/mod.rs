use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use ::blog::BlogIndex;
use axum::{http::Method, routing::get, Router};
use content::video_index::VideoIndex;
use shared::{inmemory_openai::InMemoryOpenAIQueryable, query_embedder::QueryEmbedder};
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};

use crate::state::AppState;

mod base_url;
mod blog;
mod bookmark;
mod error;
mod event;
mod health;
mod index;
mod robots;
mod room;
mod search;
mod sitemap;
mod timetable;
mod video;

pub async fn app_state(
    query_embedder: Box<dyn QueryEmbedder>,
    model_dir: &Path,
    video_content_dir: &Option<PathBuf>,
    blog_content_dir: &Path,
    current_year: u32,
    selectable_years: Vec<u32>,
) -> AppState {
    AppState {
        queryable: Arc::new(
            InMemoryOpenAIQueryable::connect(model_dir, query_embedder)
                .await
                .unwrap(),
        ),
        video_index: Arc::new(if let Some(base_path) = video_content_dir {
            VideoIndex::from_content_area(base_path).unwrap()
        } else {
            VideoIndex::empty_index()
        }),
        current_fosdem: shared::model::CurrentFosdem {
            year: current_year,
            selectable_years,
            events_updated_at: shared::model::Import::load(model_dir)
                .unwrap()
                .events_updated_at,
        },
        blog_index: Arc::new(BlogIndex::load_from_dir(blog_content_dir).unwrap()),
    }
}

pub async fn router(state: AppState, assets_dir: &Path) -> Router {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET])
        // allow requests from any origin
        .allow_origin(Any);

    Router::new()
        .route("/", get(index::index))
        .route("/health", get(health::health))
        .route("/robots.txt", get(robots::robots))
        .route("/sitemap.xml", get(sitemap::sitemap))
        .route("/rss.xml", get(blog::rss_feed))
        .route("/blog/", get(blog::blog_list))
        .route("/blog/{date}/", get(blog::blog_post))
        .route("/search", get(search::search))
        .route("/bookmarks", get(bookmark::bookmarks))
        .route("/{year}/timetable/", get(timetable::timetable))
        .route("/next/", get(timetable::next_redirect))
        .route("/event/{event_in_year_id}/", get(event::event_2025))
        .route("/{year}/event/{event_in_year_id}/", get(event::event))
        .route("/room/{room_id}/", get(room::room))
        .route("/{year}/video/{event_in_year_id}/", get(video::event_video))
        .route(
            "/{year}/video/{event_in_year_id}/captions.vtt",
            get(video::event_video_webvtt),
        )
        .layer(cors)
        .nest_service("/assets", ServeDir::new(assets_dir))
        .with_state(state)
}
