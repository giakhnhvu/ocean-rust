use super::{bitrate, kick, limit, name};
use serenity::all::{Context, Message};

pub(crate) async fn execute(
  ctx: &Context,
  message: &Message,
  prefix: &str,
  command: &str,
  args: &[&str],
) {
  match command.to_lowercase().as_str() {
    "b" | "bitrate" => bitrate(ctx, message, prefix, args).await,
    "k" | "kick" => kick(ctx, message, prefix, args).await,
    "n" | "name" => name(ctx, message, prefix, args).await,
    "l" | "limit" => limit(ctx, message, prefix, args).await,
    _ => {}
  }
}
