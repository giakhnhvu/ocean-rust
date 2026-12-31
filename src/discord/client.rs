use super::event;
use serenity::all::{
  Client, Context, EventHandler, GatewayIntents, GuildChannel, Message, Ready, VoiceState,
};
use serenity::async_trait;
use std::env;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
  async fn channel_delete(&self, _: Context, channel: GuildChannel, _: Option<Vec<Message>>) {
    event::channel_delete(&channel).await;
  }

  async fn message(&self, ctx: Context, msg: Message) {
    event::message(&ctx, &msg).await;
  }

  async fn ready(&self, ctx: Context, ready: Ready) {
    event::ready(&ctx, &ready);
  }

  async fn voice_state_update(&self, ctx: Context, old: Option<VoiceState>, new: VoiceState) {
    event::voice_state_update(&ctx, old.as_ref(), &new).await;
  }
}

pub(crate) async fn connect() -> Result<(), Box<dyn std::error::Error>> {
  let token: String = env::var("TOKEN")?;

  let intents: GatewayIntents = GatewayIntents::GUILDS
    | GatewayIntents::GUILD_MEMBERS
    | GatewayIntents::GUILD_MODERATION
    | GatewayIntents::GUILD_VOICE_STATES
    | GatewayIntents::GUILD_MESSAGES
    | GatewayIntents::GUILD_MESSAGE_REACTIONS
    | GatewayIntents::MESSAGE_CONTENT;

  let mut client: Client = Client::builder(&token, intents)
    .event_handler(Handler)
    .await?;

  client.start().await?;

  Ok(())
}
