use super::super::commands::parser;
use serenity::all::{Context, Message, MessageType};

pub(in crate::discord) async fn message(ctx: &Context, message: &Message) {
  if message.author.bot
    || message.kind != MessageType::Regular
    || message.webhook_id.is_some()
    || message.guild_id.is_none()
  {
    return;
  }

  parser(ctx, message).await;
}
