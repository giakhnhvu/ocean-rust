use std::sync::LazyLock;
use std::collections::HashSet;
use serenity::all::{
  Context,
  VoiceState
};
use tokio::sync::Mutex;
use tracing::{
  error,
  warn
};

static DELETING_CHANNELS: LazyLock<Mutex<HashSet<u64>>> =
  LazyLock::new(|| Mutex::new(HashSet::new()));

use super::repository;

pub async fn delete_temp_voice(ctx: &Context, old: &Option<VoiceState>) {
  let Some(old) = old.as_ref() else {
    return;
  };

  let (Some(guild_id), Some(channel_id)) = (old.guild_id, old.channel_id) else {
    return;
  };

  let id = channel_id.get();

  {
    let mut deleting = DELETING_CHANNELS.lock().await;

    if !deleting.insert(id) {
      return;
    }
  }

  if repository::get_temp_voice(id).await.is_none() {
    DELETING_CHANNELS.lock().await.remove(&id);
    return;
  }

  let has_members = ctx.cache.guild(guild_id)
    .map(|guild| {
      guild.voice_states.values().any(|state| {
        state.channel_id == Some(channel_id)
      })
    })
    .unwrap_or(true);

  if has_members {
    DELETING_CHANNELS.lock().await.remove(&id);
    return;
  }

  if let Err(error) = channel_id.delete(&ctx.http).await {
    error!(
            channel_id = id,
            error = %error,
            "Failed to delete temporary voice channel"
        );

    DELETING_CHANNELS.lock().await.remove(&id);
    return;
  }

  if !repository::remove_temp_voice(id).await {
    warn!(
            channel_id = id,
            "Channel deleted but Redis registration could not be removed"
        );
  }

  DELETING_CHANNELS.lock().await.remove(&id);
}
