use std::env::VarError;

use thiserror::Error;
use tracing::info;

#[derive(Debug, Error)]
#[error("{name} must be set")]
pub struct EnvError {
    name: String,
    source: VarError,
}

pub fn load_secret(name: &str) -> Result<String, EnvError> {
    let secret = std::env::var(name).map_err(|source| EnvError {
        name: name.to_string(),
        source,
    })?;
    let suffix = secret[(secret.len() - 3)..].to_string();
    info!(
        "Loaded secret with name '{}', ending with '{}'",
        name, suffix
    );
    Ok(secret)
}

pub fn load_public(name: &str) -> Result<String, EnvError> {
    let value = std::env::var(name).map_err(|source| EnvError {
        name: name.to_string(),
        source,
    })?;
    info!("Loaded public item with name '{}', value '{}'", name, value);
    Ok(value)
}
