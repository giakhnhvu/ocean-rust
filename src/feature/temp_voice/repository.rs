use std::sync::{
  LazyLock,
  OnceLock
};
use std::collections::HashMap;
use tokio::sync::RwLock;
use redis::AsyncCommands;
use redis::aio::MultiplexedConnection;
use serenity::all::{
  ChannelId,
  UserId
};
use tracing::warn;

use crate::database::redis::create_redis_client;

static TRIGGER_VOICES: LazyLock<RwLock<HashMap<u64, u64>>> =
  LazyLock::new(|| RwLock::new(HashMap::new()));

pub(super) async fn insert_trigger_voice(trigger_voice: u64, category: u64) {
  TRIGGER_VOICES.write().await
    .insert(trigger_voice, category);
}

pub(super) async fn get_trigger_voice(trigger_voice: &ChannelId) -> Option<u64> {
  TRIGGER_VOICES.read().await
    .get(&trigger_voice.get()).copied()
}

pub(crate) async fn remove_trigger_voice(trigger_voice: &u64) {
  TRIGGER_VOICES.write().await
    .remove(trigger_voice);
}

static TEMP_VOICE_REDIS: OnceLock<MultiplexedConnection> = OnceLock::new();

pub async fn init_temp_voice() -> Result<(), Box<dyn std::error::Error>> {
  let client: MultiplexedConnection = create_redis_client(0).await?;

  TEMP_VOICE_REDIS
    .set(client)
    .map_err(|_| std::io::Error::new(
      std::io::ErrorKind::AlreadyExists,
      "TEMP_VOICE_REDIS was already initialized",
    ))?;

  Ok(())
}

pub(super) async fn set_voice_pref(user_id: &UserId, name: &str) {
  let Some(mut conn) = TEMP_VOICE_REDIS.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return;
  };

  if let Err(error) = conn
    .set_ex::<_, _, ()>(format!("voice_pref:{user_id}"), name, 60)
    .await
  {
    warn!(
      user_id = %user_id,
      error = %error,
      "Failed to set voice preference registration in Redis"
    );
  }
}

pub(super) async fn get_voice_pref(user_id: &UserId) -> Option<String> {
  let Some(mut conn) = TEMP_VOICE_REDIS.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return None;
  };

  match conn.get(format!("voice_pref:{user_id}")).await {
    Ok(name) => name,
    Err(error) => {
      warn!(
        user_id = %user_id,
        error = %error,
        "Failed to get voice preference from Redis"
      );
      None
    }
  }
}

pub(super) async fn set_temp_voice(channel_id: &ChannelId, user_id: &UserId) -> bool {
  let Some(mut conn) = TEMP_VOICE_REDIS.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return false;
  };

  match conn
    .set::<String, u64, ()>(
      format!("temp_voice:{channel_id}"),
      user_id.get()
    ).await
  {
    Ok(()) => true,
    Err(error) => {
      warn!(
        channel_id = %channel_id,
        user_id = %user_id,
        error = %error,
        "Failed to set temp voice registration in Redis"
      );
      false
    }
  }
}

pub(super) async fn get_temp_voice(channel_id: &ChannelId) -> Option<UserId> {
  let Some(mut conn) = TEMP_VOICE_REDIS.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return None;
  };

  match conn
    .get::<_, Option<u64>>(
      format!("temp_voice:{channel_id}")
    ).await
  {
    Ok(user_id) => user_id.map(UserId::new),
    Err(error) => {
      warn!(
        channel_id = %channel_id,
        error = %error,
        "Failed to get temp voice registration from Redis"
      );
      None
    }
  }
}

pub(crate) async fn remove_temp_voice(channel_id: &ChannelId) {
  let Some(mut conn) = TEMP_VOICE_REDIS.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return;
  };

  if let Err(error) = conn.del::<_, usize>(format!("temp_voice:{channel_id}")).await {
    warn!(
      channel_id = %channel_id,
      error = %error,
      "Failed to remove temp voice registration from Redis"
    );
  }
}
