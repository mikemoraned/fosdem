use std::path::PathBuf;

use clap::Parser;
use openai_dive::v1::api::Client;
use shared::{env::load_secret, openai::get_embedding};
use tracing::info;

/// Write OpenAI's response to a request to embed a query, as JSON
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// text to embed
    #[arg(long)]
    query: String,

    /// where to write the response
    #[arg(long)]
    output: PathBuf,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    let client = Client::new(load_secret("OPENAI_API_KEY")?);
    let response = get_embedding(&client, &args.query).await?;
    std::fs::write(&args.output, serde_json::to_string_pretty(&response)?)?;
    info!(
        "Wrote the embedding of {:?} to {:?}",
        args.query, args.output
    );

    Ok(())
}
