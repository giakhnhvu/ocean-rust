use serenity::all::{
  Context,
  Message,
  MessageType
};

pub async fn message(_ctx: &Context, msg: &Message) {
  if msg.author.bot
    || msg.kind != MessageType::Regular
    || msg.webhook_id.is_some()
  {
    return;
  }
}
