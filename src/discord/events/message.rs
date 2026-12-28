use super::super::commands::parser;
use serenity::all::{Context, Message, MessageType};

pub(in crate::discord) async fn message(ctx: &Context, msg: &Message) {
  if msg.author.bot || msg.kind != MessageType::Regular || msg.webhook_id.is_some() {
    return;
  }

  parser(ctx, msg).await;
}
