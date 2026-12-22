use serenity::all::{Message, MessageType};

pub async fn on_message(msg: Message) {
  if msg.author.bot
    || msg.kind != MessageType::Regular
    || msg.webhook_id.is_some()
  {
    return;
  }
}
