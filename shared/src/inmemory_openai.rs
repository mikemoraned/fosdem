use std::path::{Path, PathBuf};

use thiserror::Error;
use tracing::{debug, span};

use crate::model::{Event, EventId, OpenAIVector, SearchItem};
use crate::query_embedder::QueryEmbedder;
use crate::queryable::{MAX_RELATED_EVENTS, QueryError, Queryable, YearFilter};

#[derive(Debug)]
pub struct InMemoryOpenAIQueryable {
    query_embedder: Box<dyn QueryEmbedder>,
    events: Vec<EmbeddedEvent>,
}

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("failed to open {}", path.display())]
    Open {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to parse {}", path.display())]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("no embedding for the event titled '{0}'")]
    NoEmbedding(String),
}

fn distance(lhs: &OpenAIVector, rhs: &OpenAIVector) -> f64 {
    lhs.metric_distance(rhs)
}

#[derive(Debug)]
struct EmbeddedEvent {
    event: Event,
    openai_embedding: OpenAIVector,
}

impl Queryable for InMemoryOpenAIQueryable {
    #[tracing::instrument(skip(self))]
    async fn load_all_events(&self) -> Result<Vec<Event>, QueryError> {
        Ok(self.events.iter().map(|e| e.event.clone()).collect())
    }

    #[tracing::instrument(skip(self))]
    async fn find_event_by_id(&self, event_id: EventId) -> Result<Option<Event>, QueryError> {
        Ok(self
            .events
            .iter()
            .find(|e| e.event.id == event_id)
            .map(|e| e.event.clone()))
    }

    #[tracing::instrument(skip(self))]
    async fn find_related_events(
        &self,
        title: &str,
        limit: u8,
        year_filter: YearFilter,
    ) -> Result<Vec<SearchItem>, QueryError> {
        debug!("Finding embedding for title");
        let event = match self.events.iter().find(|e| e.event.title == *title) {
            Some(e) => e,
            None => return Err(QueryError::NoEventTitled(title.to_string())),
        };

        debug!("Finding all distances from embedding");
        let mut entries = vec![];
        for embedded_event in &self.events {
            if !year_filter.includes(embedded_event.event.year) {
                continue;
            }
            if embedded_event.event.id != event.event.id {
                entries.push(SearchItem {
                    event: embedded_event.event.clone(),
                    distance: distance(&event.openai_embedding, &embedded_event.openai_embedding),
                    related: None,
                });
            }
        }
        debug!("Limiting to the top {}", limit);
        entries.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        entries.truncate(limit as usize);

        Ok(entries)
    }

    #[tracing::instrument(skip(self))]
    async fn search(
        &self,
        query: &str,
        limit: u8,
        year_filter: YearFilter,
    ) -> Result<Vec<SearchItem>, QueryError> {
        debug!("Getting embedding for query");
        let embedding = self.query_embedder.embed(query).await?;

        debug!("Finding all distances from embedding");
        let mut entries = vec![];
        for embedded_event in &self.events {
            if !year_filter.includes(embedded_event.event.year) {
                continue;
            }
            entries.push(SearchItem {
                event: embedded_event.event.clone(),
                distance: distance(&embedding, &embedded_event.openai_embedding),
                related: None,
            });
        }
        debug!("Limiting to the top {}", limit);
        entries.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        entries.truncate(limit as usize);

        span!(tracing::Level::INFO, "find_related")
            .in_scope(|| async {
                debug!("Running query to find related events");
                let mut entries_with_related = vec![];
                for mut entry in entries.into_iter() {
                    entry.related = Some(
                        self.find_related_events(
                            &entry.event.title,
                            MAX_RELATED_EVENTS,
                            year_filter,
                        )
                        .await?,
                    );
                    entries_with_related.push(entry);
                }
                debug!(
                    "Found {} Events, with related Events",
                    entries_with_related.len()
                );
                Ok(entries_with_related)
            })
            .await
    }
}

impl InMemoryOpenAIQueryable {
    pub async fn connect(
        model_dir: &Path,
        query_embedder: Box<dyn QueryEmbedder>,
    ) -> Result<InMemoryOpenAIQueryable, LoadError> {
        debug!("Loading data from {:?}", model_dir);
        Ok(InMemoryOpenAIQueryable {
            query_embedder,
            events: parsing::parse_embedded_events(model_dir)?,
        })
    }
}

pub fn load_events(model_dir: &Path) -> Result<Vec<Event>, LoadError> {
    parsing::parse_events(model_dir)
}

mod parsing {
    use std::{
        fs::File,
        io::{BufReader, Read},
        path::{Path, PathBuf},
    };

    use flate2::read::GzDecoder;
    use tracing::info;

    use crate::model::{Event, OpenAIEmbedding};

    use super::{EmbeddedEvent, LoadError};

    pub fn parse_events(model_dir: &Path) -> Result<Vec<Event>, LoadError> {
        parse_all_events(&events_path(model_dir))
    }

    fn events_path(model_dir: &Path) -> PathBuf {
        model_dir.join("events").with_extension("json")
    }

    pub fn parse_embedded_events(model_dir: &Path) -> Result<Vec<EmbeddedEvent>, LoadError> {
        let events_path = events_path(model_dir);
        let events = parse_all_events(&events_path)?;
        let embeddings_path = model_dir.join("embeddings").with_extension("json.gz");
        let embeddings: Vec<OpenAIEmbedding> = parse_all_embeddings(&embeddings_path)?;

        info!(
            "Parsing embeddings and events from {:?} and {:?}",
            events_path, embeddings_path
        );

        let mut embedded_events = vec![];
        for event in events {
            let result = embeddings.iter().find(|e| e.title == event.title);
            match result {
                Some(embedding) => embedded_events.push(EmbeddedEvent {
                    event,
                    openai_embedding: embedding.embedding.clone(),
                }),
                None => return Err(LoadError::NoEmbedding(event.title)),
            }
        }
        Ok(embedded_events)
    }

    fn parse_all_events(events_path: &Path) -> Result<Vec<Event>, LoadError> {
        info!("Loading events data from {:?}", events_path);

        let reader = reader_for_path(events_path)?;
        let mut events: Vec<Event> =
            serde_json::from_reader(reader).map_err(|source| LoadError::Parse {
                path: events_path.to_path_buf(),
                source,
            })?;
        events.sort_by_key(|a| a.id);
        info!("Loaded events data from {:?}", events_path);
        Ok(events)
    }

    fn parse_all_embeddings(embeddings_path: &Path) -> Result<Vec<OpenAIEmbedding>, LoadError> {
        info!("Loading embeddings data from {:?}", embeddings_path);

        let reader = reader_for_path(embeddings_path)?;
        let embeddings = serde_json::from_reader(reader).map_err(|source| LoadError::Parse {
            path: embeddings_path.to_path_buf(),
            source,
        })?;
        info!("Loaded embeddings data from {:?}", embeddings_path);
        Ok(embeddings)
    }

    fn reader_for_path(path: &Path) -> Result<BufReader<Box<dyn Read>>, LoadError> {
        let file = File::open(path).map_err(|source| LoadError::Open {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(BufReader::new(
            if path.extension().is_some_and(|ext| ext == "gz") {
                Box::new(GzDecoder::new(file))
            } else {
                Box::new(file)
            },
        ))
    }
}
