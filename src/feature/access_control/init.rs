use super::hierarchy;
use crate::common::load;
use serenity::all::RoleId;
use std::{collections::HashMap, path::PathBuf};

pub(crate) async fn initialize() -> Result<(), Box<dyn std::error::Error>> {
  let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/access_control.json");

  let config: HashMap<String, HashMap<String, u8>> = load(path)?;

  if let Some(roles) = config.get("role") {
    for (role_id, weight) in roles {
      hierarchy::insert_role_weight(RoleId::new(role_id.parse()?), *weight);
    }
  }

  if let Some(commands) = config.get("command") {
    for (command, weight) in commands {
      hierarchy::insert_command_weight(command.clone(), *weight);
    }
  }

  tracing::info!("Access control initialized");

  Ok(())
}
