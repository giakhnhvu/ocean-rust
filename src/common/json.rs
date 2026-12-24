use serde::de::DeserializeOwned;
use std::path::Path;

pub fn load<T>(path: impl AsRef<Path>) -> Result<T, JsonError> where T: DeserializeOwned, {
  let path = path.as_ref();

  let content = std::fs::read_to_string(path).map_err(|error| {
    JsonError::Read {
      path: path.display().to_string(),
      source: error,
    }
  })?;

  serde_json::from_str(&content).map_err(|error| {
    JsonError::Parse {
      path: path.display().to_string(),
      source: error,
    }
  })
}

#[derive(Debug, thiserror::Error)]
pub enum JsonError {
  #[error("Failed to read JSON file '{path}': {source}")]
  Read {
    path: String,
    #[source]
    source: std::io::Error,
  },

  #[error("Failed to parse JSON file '{path}': {source}")]
  Parse {
    path: String,
    #[source]
    source: serde_json::Error,
  },
}
