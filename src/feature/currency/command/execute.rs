use super::{cash, give};
use serenity::all::{Context, Message};

pub(crate) async fn execute(
  ctx: &Context,
  message: &Message,
  prefix: &str,
  command: &str,
  args: &[&str],
) {
  match command.to_lowercase().as_str() {
    "c" | "cash" => cash(ctx, message, args).await,
    "g" | "give" => give(ctx, message, prefix, args).await,
    _ => {}
  }
}
