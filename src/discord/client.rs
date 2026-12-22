use std::env;

use serenity::async_trait;
use serenity::all::{Client, Context, EventHandler, GatewayIntents, Message, Ready};

use super::events;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
  async fn message(&self, _: Context, msg: Message) {
    events::message::on_message(msg).await;
  }

  async fn ready(&self, _: Context, ready: Ready) {
    events::ready::on_ready(ready).await;
  }
}

pub async fn connect() -> Result<(), Box<dyn std::error::Error>> {
  let token = env::var("TOKEN")?;

  let intents = GatewayIntents::GUILDS
    | GatewayIntents::GUILD_MEMBERS
    | GatewayIntents::GUILD_MODERATION
    | GatewayIntents::GUILD_VOICE_STATES
    | GatewayIntents::GUILD_MESSAGES
    | GatewayIntents::GUILD_MESSAGE_REACTIONS
    | GatewayIntents::MESSAGE_CONTENT;

  let mut client = Client::builder(&token, intents)
    .event_handler(Handler)
    .await?;

  client.start().await?;

  Ok(())
}
