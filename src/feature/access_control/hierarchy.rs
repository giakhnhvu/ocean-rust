use serenity::all::RoleId;
use std::sync::RwLock;
use std::{collections::HashMap, sync::LazyLock};

static ROLE_WEIGHTS: LazyLock<RwLock<HashMap<RoleId, u8>>> =
  LazyLock::new(|| RwLock::new(HashMap::new()));

pub(super) fn insert_role_weight(role_id: RoleId, weight: u8) {
  ROLE_WEIGHTS.write().unwrap().insert(role_id, weight);
}

pub(super) fn get_role_weight(role_id: &RoleId) -> u8 {
  ROLE_WEIGHTS
    .read()
    .unwrap()
    .get(role_id)
    .copied()
    .unwrap_or(0)
}

static COMMAND_WEIGHTS: LazyLock<RwLock<HashMap<String, u8>>> =
  LazyLock::new(|| RwLock::new(HashMap::new()));

pub(super) fn insert_command_weight(command: String, weight: u8) {
  COMMAND_WEIGHTS.write().unwrap().insert(command, weight);
}

pub(super) fn get_command_weight(command: &str) -> u8 {
  COMMAND_WEIGHTS
    .read()
    .unwrap()
    .get(command)
    .copied()
    .unwrap_or(0)
}
