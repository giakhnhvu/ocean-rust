use std::collections::HashSet;
use std::path::PathBuf;

use super::parser::insert_prefix;
use crate::common::json::load;

pub(crate) async fn initialize() -> Result<(), Box<dyn std::error::Error>> {
  let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/prefixes.json");

  let prefixes: HashSet<String> = load(path)?;

  for prefix in prefixes {
    insert_prefix(&*prefix).await;
  }

  Ok(())
}
