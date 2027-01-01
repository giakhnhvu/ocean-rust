use super::config;
use crate::common::load;
use std::{collections::HashMap, path::PathBuf};

pub(crate) async fn init() -> Result<(), Box<dyn std::error::Error>> {
  let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/currency.json");

  let config: HashMap<String, String> = load(path)?;

  if let Some(name) = config.get("name") {
    config::insert_currency_config("name", name);
  }

  if let Some(icon) = config.get("icon") {
    config::insert_currency_config("icon", icon);
  }

  tracing::info!("Currency initialized");

  Ok(())
}
