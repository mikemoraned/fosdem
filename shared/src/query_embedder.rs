use std::fmt::Debug;

use async_trait::async_trait;
use openai_dive::v1::api::Client;

use crate::model::{OpenAIEmbedding, OpenAIVector};
use crate::openai::get_embedding;

#[async_trait]
pub trait QueryEmbedder: Debug + Send + Sync {
    async fn embed(&self, query: &str) -> Result<OpenAIVector, Box<dyn std::error::Error>>;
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
    async fn embed(&self, query: &str) -> Result<OpenAIVector, Box<dyn std::error::Error>> {
        let response = get_embedding(&self.client, query).await?;
        OpenAIEmbedding::embedding_from_response(&response)
    }
}
