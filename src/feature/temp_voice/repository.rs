use std::{
  collections::HashMap,
  error::Error,
  sync::{
    LazyLock,
    OnceLock,
  }
};
use tokio::sync::RwLock;
use redis::AsyncCommands;
use serenity::all::{
  ChannelId,
  UserId
};
use tracing::warn;

use crate::database::{
  create_redis_client,
  get_postgres_pool
};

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

pub(super) async fn remove_trigger_voice(trigger_voice: &u64) {
  TRIGGER_VOICES.write().await
    .remove(trigger_voice);
}

static TEMP_VOICE_REDIS: OnceLock<redis::aio::MultiplexedConnection> = OnceLock::new();

pub(crate) async fn init_redis() -> Result<(), Box<dyn Error>> {
  let client = create_redis_client(0).await?;

  TEMP_VOICE_REDIS
    .set(client)
    .map_err(|_| std::io::Error::new(
      std::io::ErrorKind::AlreadyExists,
      "Redis connection was already initialized",
    ))?;

  Ok(())
}

pub(super) async fn set_voice_pref(user_id: &UserId, name: &str) {
  tokio::join!(
    async {
      let Some(mut redis) = TEMP_VOICE_REDIS.get().cloned() else {
        warn!("Redis connection is not initialized");
        return;
      };

      if let Err(error) = redis
        .set_ex::<_, _, ()>(format!("voice_pref:{user_id}"), name, 604_800)
        .await
      {
        warn!(
          user_id = %user_id,
          error = %error,
          "Failed to set voice preference in Redis"
        );
      }
    },
    async {
      let Some(postgres) = get_postgres_pool() else {
        warn!("Postgres connection is not initialized");
        return;
      };

      if let Err(error) = sqlx::query(
        "INSERT INTO voice_pref (user_id, name)
         VALUES ($1, $2)
         ON CONFLICT (user_id)
         DO UPDATE SET name = EXCLUDED.name"
      )
        .bind(user_id.get() as i64)
        .bind(name)
        .execute(postgres)
        .await
      {
        warn!(
          user_id = %user_id,
          error = %error,
          "Failed to set voice preference in Postgres"
        );
      }
    }
  );
}

pub(super) async fn get_voice_pref(user_id: &UserId) -> Option<String> {
  let key = format!("voice_pref:{user_id}");

  if let Some(mut redis) = TEMP_VOICE_REDIS.get().cloned() {
    match redis.get::<_, Option<String>>(&key).await {
      Ok(Some(name)) => return Some(name),
      Ok(None) => {},
      Err(error) => {
        warn!(
          user_id = %user_id,
          error = %error,
          "Failed to get voice preference from Redis"
        );
      }
    }
  }

  let Some(postgres) = get_postgres_pool() else {
    warn!("Temp voice Postgres connection is not initialized");
    return None;
  };

  let name = match sqlx::query_scalar::<_, String>(
    "SELECT name FROM voice_pref WHERE user_id = $1"
  )
    .bind(user_id.get() as i64)
    .fetch_optional(postgres)
    .await
  {
    Ok(name) => name?,
    Err(error) => {
      warn!(
        user_id = %user_id,
        error = %error,
        "Failed to get voice preference from Postgres"
      );
      return None;
    }
  };

  if let Some(mut redis) = TEMP_VOICE_REDIS.get().cloned() {
    let key = key.clone();
    let name = name.clone();

    tokio::spawn(async move {
      if let Err(error) = redis
        .set_ex::<_, _, ()>(key, name, 604_800)
        .await
      {
        warn!(
          error = %error,
          "Failed to cache voice preference in Redis"
        );
      }
    });
  }

  Some(name)
}

pub(super) async fn set_temp_voice(channel_id: &ChannelId, user_id: &UserId) {
  let Some(mut conn) = TEMP_VOICE_REDIS.get().cloned() else {
    warn!("Temp voice Redis connection is not initialized");
    return;
  };

  match conn
    .set::<String, u64, ()>(
      format!("temp_voice:{channel_id}"),
      user_id.get()
    ).await
  {
    Ok(()) => (),
    Err(error) => {
      warn!(
        channel_id = %channel_id,
        user_id = %user_id,
        error = %error,
        "Failed to set temp voice in Redis"
      );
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
        "Failed to get temp voice from Redis"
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
