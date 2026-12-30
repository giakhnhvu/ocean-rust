use crate::feature::temp_voice::{bitrate, kick, limit, name};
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
    "b" | "bitrate" => bitrate(ctx, message, prefix, &args).await,
    "k" | "kick" => kick(ctx, message, prefix, &args).await,
    "n" | "name" => name(ctx, message, prefix, &args).await,
    "l" | "limit" => limit(ctx, message, prefix, &args).await,
    _ => {}
  }
}
