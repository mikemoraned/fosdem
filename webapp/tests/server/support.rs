use std::path::{Path, PathBuf};

use async_trait::async_trait;
use axum::body::{Body, Bytes};
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use openai_dive::v1::error::APIError;
use openai_dive::v1::resources::embedding::EmbeddingResponse;
use shared::model::{OpenAIEmbedding, OpenAIVector};
use shared::query_embedder::{EmbedError, QueryEmbedder};
use test_shared::SEARCH_TERM;
use tower::ServiceExt;
use webapp::router::{app_state, router};

const WEBAPP_DIR: &str = env!("CARGO_MANIFEST_DIR");

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl Reply {
    pub fn text(&self) -> String {
        String::from_utf8(self.body.to_vec()).expect("a body in UTF-8")
    }

    pub fn location(&self) -> &str {
        self.headers
            .get(header::LOCATION)
            .expect("a Location header")
            .to_str()
            .expect("an ASCII header")
    }
}

pub async fn app() -> Router {
    app_with(Box::new(CapturedQueryEmbedder)).await
}

pub async fn app_with(query_embedder: Box<dyn QueryEmbedder>) -> Router {
    let state = app_state(
        query_embedder,
        &in_repo("shared/data/model"),
        &None,
        &in_repo("blog/content/posts"),
        2027,
        vec![2024, 2025, 2026, 2027],
    )
    .await
    .expect("an app state");
    router(state, &in_repo("assets")).await
}

pub async fn get(app: &Router, path: &str) -> Reply {
    get_with_host(app, path, "localhost").await
}

pub async fn get_with_host(app: &Router, path: &str, host: &str) -> Reply {
    let request = Request::get(path)
        .header(header::HOST, host)
        .body(Body::empty())
        .expect("a request");
    let response = app.clone().oneshot(request).await.expect("a response");
    let status = response.status();
    let headers = response.headers().clone();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the body");
    Reply {
        status,
        headers,
        body,
    }
}

fn in_repo(path: &str) -> PathBuf {
    Path::new(WEBAPP_DIR).join("..").join(path)
}

#[derive(Debug)]
struct CapturedQueryEmbedder;

#[async_trait]
impl QueryEmbedder for CapturedQueryEmbedder {
    async fn embed(&self, query: &str) -> Result<OpenAIVector, EmbedError> {
        assert_eq!(
            query, SEARCH_TERM,
            "the only query with a captured embedding"
        );
        let path =
            Path::new(WEBAPP_DIR).join(format!("tests/fixtures/embedding_of_{SEARCH_TERM}.json"));
        let captured = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "the captured embedding of '{SEARCH_TERM}' at {}: {error}",
                path.display()
            )
        });
        let response: EmbeddingResponse =
            serde_json::from_str(&captured).expect("a captured EmbeddingResponse");
        Ok(OpenAIEmbedding::embedding_from_response(&response)?)
    }
}

#[derive(Debug)]
pub struct FailingQueryEmbedder;

#[async_trait]
impl QueryEmbedder for FailingQueryEmbedder {
    async fn embed(&self, _query: &str) -> Result<OpenAIVector, EmbedError> {
        Err(EmbedError::OpenAI(APIError::ServerError(
            "no embedding".to_string(),
        )))
    }
}
