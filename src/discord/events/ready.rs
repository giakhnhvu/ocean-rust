use tracing::info;
use serenity::all::{Ready};

pub async fn on_ready(ready: Ready) {
  let discriminator = ready.user.discriminator
    .map_or_else(|| "0".to_string(), |d| format!("{d:04}"));

  info!("Logged in as {}#{}", ready.user.name, discriminator);
}
