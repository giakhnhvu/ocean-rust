use std::env;
use serenity::async_trait;
use serenity::all::{
  Client,
  GatewayIntents,
  EventHandler,
  Context,
  Message,
  VoiceState,
  GuildChannel
};
use super::events;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
  async fn channel_delete(&self, _: Context, channel: GuildChannel, _: Option<Vec<Message>>) {
    events::channel_delete::channel_delete(&channel).await;
  }

  async fn message(&self, ctx: Context, msg: Message) {
    events::message::message(&ctx, &msg).await;
  }

  async fn voice_state_update(&self, ctx: Context, old: Option<VoiceState>, new: VoiceState) {
    events::voice_state_update::voice_state_update(&ctx, old.as_ref(), &new).await;
  }
}

pub async fn connect() -> Result<(), Box<dyn std::error::Error>> {
  let token:String = env::var("TOKEN")
    .expect("TOKEN must be set");

  let intents:GatewayIntents = GatewayIntents::GUILDS
    | GatewayIntents::GUILD_MEMBERS
    | GatewayIntents::GUILD_MODERATION
    | GatewayIntents::GUILD_VOICE_STATES
    | GatewayIntents::GUILD_MESSAGES
    | GatewayIntents::GUILD_MESSAGE_REACTIONS
    | GatewayIntents::MESSAGE_CONTENT;

  let mut client:Client = Client::builder(&token, intents)
    .event_handler(Handler)
    .await?;

  client.start().await?;

  Ok(())
}
