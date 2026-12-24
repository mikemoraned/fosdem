use std::fmt::Debug;

use async_trait::async_trait;
use openai_dive::v1::{api::Client, error::APIError};
use thiserror::Error;

use crate::model::{OpenAIEmbedding, OpenAIVector, UnsupportedEncoding};
use crate::openai::get_embedding;

#[derive(Debug, Error)]
pub enum EmbedError {
    #[error("OpenAI failed to embed the query")]
    OpenAI(#[from] APIError),
    #[error(transparent)]
    UnsupportedEncoding(#[from] UnsupportedEncoding),
}

#[async_trait]
pub trait QueryEmbedder: Debug + Send + Sync {
    async fn embed(&self, query: &str) -> Result<OpenAIVector, EmbedError>;
}

#[derive(Debug)]
pub struct OpenAIQueryEmbedder {
    client: Client,
}

impl OpenAIQueryEmbedder {
    pub fn new(api_key: &str) -> OpenAIQueryEmbedder {
        OpenAIQueryEmbedder {
            client: Client::new(api_key.into()),
        }
    }
}

#[async_trait]
impl QueryEmbedder for OpenAIQueryEmbedder {
    async fn embed(&self, query: &str) -> Result<OpenAIVector, EmbedError> {
        let response = get_embedding(&self.client, query).await?;
        Ok(OpenAIEmbedding::embedding_from_response(&response)?)
    }
}
