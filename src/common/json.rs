use serde::de::DeserializeOwned;
use serde_json::from_str;
use std::{
  fs::read_to_string,
  path::Path
};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum JsonError {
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

pub(crate) fn load<T>(path: impl AsRef<Path>) -> Result<T, JsonError> where T: DeserializeOwned, {
  let path = path.as_ref();

  let content = read_to_string(path)
    .map_err(|error| {
      JsonError::Read {
        path: path.display().to_string(),
        source: error,
      }
    })?;

  from_str(&content)
    .map_err(|error| {
      JsonError::Parse {
        path: path.display().to_string(),
        source: error,
      }
    })
}
