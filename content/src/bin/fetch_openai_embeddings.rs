use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::PathBuf;
use std::time::Duration;

use clap::Parser;

use content::video_index::VideoIndex;
use openai_dive::v1::api::Client;

use openai_dive::v1::resources::embedding::{
    EmbeddingInput, EmbeddingParameters, EmbeddingResponse,
};

use reqwest::ClientBuilder;
use shared::cli::progress_bar;
use shared::env::load_secret;
use shared::model::{self, Event, OpenAIEmbedding};
use subtp::vtt::VttBlock;
use tracing::{debug, info, warn};

/// Fetch Embeddings
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// model area, where input events are, and where embeddings will be written
    #[arg(long)]
    model_dir: PathBuf,

    /// timeout for each embedding request, such as 2m
    #[arg(long, value_parser = humantime::parse_duration, default_value = "30s")]
    timeout: Duration,

    /// maximum number of retries for embedding requests
    #[arg(long, default_value = "5")]
    retries: u32,

    /// include slide content in each event's embedding
    #[arg(long, requires = "slide_content_dir")]
    include_slide_content: bool,

    /// path to slide content directory
    #[arg(long)]
    slide_content_dir: Option<PathBuf>,

    /// include video content in each event's embedding
    #[arg(long, requires = "video_content_dir")]
    include_video_content: bool,

    /// path to video content directory
    #[arg(long)]
    video_content_dir: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    info!("args: {:?}", args);

    let openai_api_key = load_secret("OPENAI_API_KEY")?;

    let reqwest_client = ClientBuilder::new().timeout(args.timeout).build()?;

    let openai_client = Client {
        api_key: openai_api_key,
        http_client: reqwest_client,
        ..Default::default()
    };

    let events_path = args.model_dir.join("events").with_extension("json");

    info!("Reading events from {} ... ", events_path.display());
    let reader = BufReader::new(File::open(events_path)?);
    let events: Vec<Event> = serde_json::from_reader(reader)?;

    let mut slide_content_for_event: HashMap<model::EventId, String> = HashMap::new();
    if args.include_slide_content
        && let Some(base_path) = args.slide_content_dir
    {
        info!("Fetching slide content from {:?} ... ", base_path);
        let mut slide_content_count = 0;
        for event in events.iter() {
            let slide_content_path = base_path.join(event.id.to_string()).with_extension("txt");
            if slide_content_path.exists() {
                let mut file = File::open(slide_content_path)?;
                let mut slide_content = String::new();
                file.read_to_string(&mut slide_content)?;
                slide_content_for_event.insert(event.id, slide_content);
                slide_content_count += 1;
            }
        }
        info!("Read {} events with slide content ", slide_content_count);
    }

    let video_index = if args.include_video_content
        && let Some(base_path) = args.video_content_dir
    {
        VideoIndex::from_content_area(&base_path)?
    } else {
        VideoIndex::empty_index()
    };

    let embedding_path = args.model_dir.join("embeddings").with_extension("json");

    info!(
        "Looking up and writing embeddings to {} ... ",
        embedding_path.display()
    );
    let mut embeddings = vec![];
    let progress = progress_bar(events.len() as u64);
    for event in events.into_iter() {
        let response = get_embedding(
            &openai_client,
            args.retries,
            &event,
            &slide_content_for_event,
            &video_index,
        )
        .await?;
        let embedding = OpenAIEmbedding {
            title: event.title,
            embedding: OpenAIEmbedding::embedding_from_response(&response)?,
        };
        embeddings.push(embedding);
        progress.inc(1);
    }

    let embedding_file = File::create(embedding_path)?;
    let mut writer = BufWriter::new(embedding_file);
    serde_json::to_writer(&mut writer, &embeddings)?;
    writer.flush()?;

    Ok(())
}

async fn get_embedding(
    client: &Client,
    max_retries: u32,
    event: &Event,
    slide_content_for_event: &HashMap<model::EventId, String>,
    video_index: &VideoIndex,
) -> Result<EmbeddingResponse, Box<dyn std::error::Error>> {
    let mut preferred_input = String::new();
    use std::fmt::Write;

    writeln!(preferred_input, "{}", format_basic_input(event))?;
    if let Some(slide_content) = slide_content_for_event.get(&event.id) {
        writeln!(preferred_input, "Slides:{}", slide_content)?;
    }
    if let Some(video_content) = video_index.webvtt_for_event_id(event.id) {
        let mut block_content: Vec<_> = video_content
            .blocks
            .iter()
            .map(|b| match b {
                VttBlock::Que(cue) => cue.payload.join("\n"),
                _ => "".into(),
            })
            .collect();
        block_content.dedup();
        debug!("[{}] blocks: {:?}", event.id, block_content);
        writeln!(preferred_input, "Subtitles:{}", block_content.join("\n"))?;
    }

    let trimmed_input = trim_input(&preferred_input)?;

    let parameters = EmbeddingParameters {
        model: "text-embedding-ada-002".to_string(),
        input: EmbeddingInput::String(trimmed_input),
        encoding_format: None,
        user: None,
        dimensions: None,
    };

    let mut retries = 0;
    loop {
        match client.embeddings().create(parameters.clone()).await {
            Ok(response) => return Ok(response),
            Err(e) => {
                retries += 1;
                if retries > max_retries {
                    return Err(format!(
                        "[{}] error: \'{}\', even after {} retries (max: {})",
                        event.id, e, retries, max_retries
                    )
                    .into());
                } else {
                    warn!(
                        "[{}] error: \'{}\', will retry (retry count = {})",
                        event.id, e, retries
                    );
                }
            }
        }
    }
}

fn format_basic_input(event: &Event) -> String {
    let lines: Vec<String> = vec![
        format!("FOSDEM Conference Event {}", event.year),
        format!("Title: {}", event.title),
        format!("Track: {}", event.track),
        format!("Abstract: {}", event.r#abstract),
        format!(
            "Presenter: {}",
            event
                .presenters
                .iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ];
    lines.join("\n")
}

fn trim_input(input: &str) -> Result<String, Box<dyn std::error::Error>> {
    use tiktoken_rs::cl100k_base;
    let max_tokens = 8192 - 100;
    let token_estimator = cl100k_base()?;

    let tokens = token_estimator.split_by_token(input, false)?;
    let trimmed: Vec<_> = tokens.into_iter().take(max_tokens).collect();
    Ok(trimmed.join(""))
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    const BINARY_NAME: &str = "fetch_openai_embeddings";
    const MODEL_DIR: &str = "model";

    #[test]
    fn test_timeout_reads_a_span() {
        let args = Args::try_parse_from([BINARY_NAME, "--model-dir", MODEL_DIR, "--timeout", "2m"])
            .unwrap();

        assert_eq!(args.timeout, Duration::from_secs(2 * 60));
    }

    #[test]
    fn test_timeout_defaults_to_30_seconds() {
        let args = Args::try_parse_from([BINARY_NAME, "--model-dir", MODEL_DIR]).unwrap();

        assert_eq!(args.timeout, Duration::from_secs(30));
    }

    #[test]
    fn test_include_slide_content_requires_a_directory() {
        let error = Args::try_parse_from([
            BINARY_NAME,
            "--model-dir",
            MODEL_DIR,
            "--include-slide-content",
        ])
        .unwrap_err();

        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn test_include_video_content_requires_a_directory() {
        let error = Args::try_parse_from([
            BINARY_NAME,
            "--model-dir",
            MODEL_DIR,
            "--include-video-content",
        ])
        .unwrap_err();

        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }
}
