use std::path::{Path, PathBuf};

use clap::Parser;
use fly::tracing::{init_opentelemetry_from_environment, init_safe_default_from_environment};
use shared::{env::load_secret, query_embedder::OpenAIQueryEmbedder};
use tokio::net::TcpListener;
use tracing::info;
use webapp::router::{app_state, router};

/// start on fly.io
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// current year of the events
    #[arg(short, long)]
    current_year: u32,

    /// selectable years for filtering
    #[arg(short, long, value_delimiter = ' ')]
    selectable_years: Vec<u32>,

    /// model directory, which holds the events and their embeddings
    #[arg(short, long)]
    model_dir: PathBuf,

    /// serve video content
    #[arg(long, requires = "video_content_dir")]
    include_video_content: bool,

    /// path to video content directory
    #[arg(long)]
    video_content_dir: Option<PathBuf>,

    /// path to blog posts directory
    #[arg(long)]
    blog_content_dir: PathBuf,

    /// enable opentelemetry
    #[arg(long)]
    opentelemetry: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.opentelemetry {
        match init_opentelemetry_from_environment() {
            Ok(_) => {
                info!("Opentelemetry initialised")
            }
            Err(e) => {
                println!(
                    "Failed to initialise Opentelemetry ('{:?}'), falling back to default",
                    e
                );
                init_safe_default_from_environment();
            }
        }
    } else {
        init_safe_default_from_environment();
    }

    let openai_api_key = load_secret("OPENAI_API_KEY")?;
    let video_content_dir = if args.include_video_content {
        args.video_content_dir
    } else {
        None
    };
    let app_state = app_state(
        Box::new(OpenAIQueryEmbedder::new(&openai_api_key)),
        &args.model_dir,
        &video_content_dir,
        &args.blog_content_dir,
        args.current_year,
        args.selectable_years,
    )
    .await?;

    let app = router(app_state, Path::new("assets")).await;

    let listener = TcpListener::bind("0.0.0.0:8000").await?;
    info!("will listen on {:?}", listener);
    axum::serve(listener, app).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    const BINARY_NAME: &str = "fly";
    const CURRENT_YEAR: &str = "2027";
    const MODEL_DIR: &str = "model";
    const BLOG_CONTENT_DIR: &str = "posts";

    #[test]
    fn test_include_video_content_requires_a_directory() {
        let error = Args::try_parse_from([
            BINARY_NAME,
            "--current-year",
            CURRENT_YEAR,
            "--model-dir",
            MODEL_DIR,
            "--blog-content-dir",
            BLOG_CONTENT_DIR,
            "--include-video-content",
        ])
        .unwrap_err();

        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }
}
