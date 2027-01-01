use std::{
  collections::HashMap,
  sync::{LazyLock, RwLock},
};

static CURRENCY: LazyLock<RwLock<HashMap<String, String>>> =
  LazyLock::new(|| RwLock::new(HashMap::new()));

pub(super) fn insert_currency_config(cfg: &str, value: &str) {
  CURRENCY
    .write()
    .unwrap()
    .insert(cfg.to_string(), value.to_string());
}

pub(super) fn get_currency_config(cfg: &str) -> Option<String> {
  CURRENCY.read().unwrap().get(cfg).cloned()
}
