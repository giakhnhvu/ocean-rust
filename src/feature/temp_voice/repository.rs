use std::collections::HashMap;
use std::sync::{
  LazyLock,
  OnceLock
};
use tokio::sync::RwLock;
use redis::AsyncCommands;
use redis::aio::MultiplexedConnection;
use tracing::warn;
use crate::database::redis::create_redis_client;

static TRIGGER_VOICES: LazyLock<RwLock<HashMap<u64, u64>>> =
  LazyLock::new(|| RwLock::new(HashMap::new()));

pub(super) async fn insert_trigger_voice(trigger_voice: u64, category: u64) {
  TRIGGER_VOICES.write().await
    .insert(trigger_voice, category);
}

pub(super) async fn get_trigger_voice(trigger_voice: u64) -> Option<u64> {
  TRIGGER_VOICES.read().await
    .get(&trigger_voice).copied()
}

pub(super) async fn remove_trigger_voice(trigger_voice: u64) {
  TRIGGER_VOICES.write().await
    .remove(&trigger_voice);
}

static TEMP_VOICE_CACHE: OnceLock<MultiplexedConnection> = OnceLock::new();

pub async fn init_temp_voice() {
  let client: MultiplexedConnection = create_redis_client(0).await
    .expect("Failed to create Redis client");

  TEMP_VOICE_CACHE.set(client)

    .expect("Failed to set Redis client");
}

pub(super) async fn set_voice_pref(user_id: u64, name: String) -> bool {
  let Some(mut conn) = TEMP_VOICE_CACHE.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return false;
  };

  match conn.hset::<_, _, _, ()>("voice_prefs", user_id, &name).await {
    Ok(()) => true,
    Err(error) => {
      warn!(
        user_id,
        name,
        error = %error,
        "Failed to set voice preference registration in Redis"
      );
      false
    }
  }
}

pub(super) async fn get_voice_pref(user_id: u64) -> Option<String> {
  let Some(mut conn) = TEMP_VOICE_CACHE.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return None;
  };

  match conn.hget("voice_prefs", user_id).await {
    Ok(name) => name,
    Err(error) => {
      warn!(
        user_id,
        error = %error,
        "Failed to retrieve voice preference from Redis"
      );
      None
    }
  }
}

pub(super) async fn set_temp_voice(channel_id: u64, user_id: u64) -> bool {
  let Some(mut conn) = TEMP_VOICE_CACHE.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return false;
  };

  match conn.hset::<_, _, _, ()>("temp_voices", channel_id, user_id).await {
    Ok(()) => true,
    Err(error) => {
      warn!(
        channel_id,
        user_id,
        error = %error,
        "Failed to set temp voice registration in Redis"
      );
      false
    }
  }
}

pub(super) async fn get_temp_voice(channel_id: u64) -> Option<u64> {
  let Some(mut conn) = TEMP_VOICE_CACHE.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return None;
  };

  match conn.hget("temp_voices", channel_id).await {
    Ok(user_id) => user_id,
    Err(error) => {
      warn!(
        channel_id,
        error = %error,
        "Failed to retrieve temp voice registration from Redis"
      );
      None
    }
  }
}

pub(super) async fn remove_temp_voice(channel_id: u64) -> bool {
  let Some(mut conn) = TEMP_VOICE_CACHE.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return false;
  };

  match conn.hdel::<_, _, ()>("temp_voices", channel_id).await {
    Ok(()) => true,
    Err(error) => {
      warn!(
        channel_id,
        error = %error,
        "Failed to remove temp voice registration from Redis"
      );
      false
    }
  }
}
