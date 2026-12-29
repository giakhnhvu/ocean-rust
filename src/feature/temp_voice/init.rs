use super::repository;
use crate::common::json::load;
use std::collections::HashMap;
use std::path::PathBuf;

pub(crate) async fn initialize() -> Result<(), Box<dyn std::error::Error>> {
  let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/temp_voice.json");

  let trigger_voices: HashMap<String, u64> = load(path)?;

  for (trigger_voice, category) in trigger_voices {
    let trigger_voice = trigger_voice.parse::<u64>()?;

    repository::insert_trigger_voice(trigger_voice, category).await;
  }

  tracing::info!("Temp voice initialized");

  Ok(())
}
