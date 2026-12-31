use super::avatar;
use crate::feature::{currency, temp_voice};
use serenity::all::{Context, Message};
use std::collections::HashSet;
use std::sync::LazyLock;
use tokio::sync::RwLock;

static PREFIXES: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

pub(super) async fn insert_prefix(prefix: &str) {
  PREFIXES.write().await.insert(prefix.to_lowercase());
}

pub(in crate::discord) async fn parser(ctx: &Context, message: &Message) {
  let content = message.content.trim();

  let mut parts = content.split_whitespace();

  let Some(prefix) = parts.next() else { return };
  let Some(command) = parts.next() else { return };

  let args: Vec<&str> = parts.collect();

  let prefixes = PREFIXES.read().await;
  if !prefixes.contains(&prefix.to_lowercase()) {
    return;
  }

  match command.to_lowercase().as_str() {
    "av" | "avatar" => avatar(ctx, message, &args).await,
    _ => {
      tokio::join!(
        currency::execute(ctx, message, prefix, command, &args),
        temp_voice::execute(ctx, message, prefix, command, &args)
      );
    }
  }
}
