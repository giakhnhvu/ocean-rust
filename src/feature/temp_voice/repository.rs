use crate::database::{get_postgres_pool, get_redis_client};
use redis::AsyncCommands;
use serenity::all::{ChannelId, UserId};
use std::{collections::HashMap, sync::LazyLock};
use tokio::sync::RwLock;
use tracing::warn;

static TRIGGER_VOICES: LazyLock<RwLock<HashMap<u64, u64>>> =
  LazyLock::new(|| RwLock::new(HashMap::new()));

pub(super) async fn insert_trigger_voice(trigger_voice: u64, category: u64) {
  TRIGGER_VOICES.write().await.insert(trigger_voice, category);
}

pub(super) async fn get_trigger_voice(trigger_voice: &ChannelId) -> Option<u64> {
  TRIGGER_VOICES
    .read()
    .await
    .get(&trigger_voice.get())
    .copied()
}

pub(super) async fn remove_trigger_voice(trigger_voice: &u64) {
  TRIGGER_VOICES.write().await.remove(trigger_voice);
}

pub(super) async fn set_voice_pref(user_id: &UserId, name: &str) {
  tokio::join!(
    async {
      match get_redis_client() {
        Some(client) => match client.get_multiplexed_async_connection().await {
          Ok(mut redis) => {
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
          }
          Err(error) => warn!(user_id = %user_id, error = %error, "Failed to connect to Redis"),
        },
        None => warn!("Redis client is not initialized"),
      }
    },
    async {
      let Some(postgres) = get_postgres_pool() else {
        warn!("PostgreSQL pool is not initialized");
        return;
      };

      if let Err(error) = sqlx::query(
        "INSERT INTO voice_pref (user_id, name)
         VALUES ($1, $2)
         ON CONFLICT (user_id)
         DO UPDATE SET name = EXCLUDED.name",
      )
      .bind(user_id.get() as i64)
      .bind(name)
      .execute(postgres)
      .await
      {
        warn!(
          user_id = %user_id,
          error = %error,
          "Failed to set voice preference in PostgreSQL"
        );
      }
    }
  );
}

pub(super) async fn get_voice_pref(user_id: &UserId) -> Option<String> {
  let key = format!("voice_pref:{user_id}");

  if let Some(client) = get_redis_client() {
    match client.get_multiplexed_async_connection().await {
      Ok(mut redis) => match redis.get::<_, Option<String>>(&key).await {
        Ok(Some(name)) => return Some(name),
        Ok(None) => {}
        Err(error) => {
          warn!(
            user_id = %user_id,
            error = %error,
            "Failed to get voice preference from Redis"
          );
        }
      },
      Err(error) => {
        warn!(user_id = %user_id, error = %error, "Failed to connect to Redis");
      }
    }
  }

  let Some(postgres) = get_postgres_pool() else {
    warn!("PostgreSQL pool is not initialized");
    return None;
  };

  let name = match sqlx::query_scalar::<_, String>("SELECT name FROM voice_pref WHERE user_id = $1")
    .bind(user_id.get() as i64)
    .fetch_optional(postgres)
    .await
  {
    Ok(name) => name?,
    Err(error) => {
      warn!(
        user_id = %user_id,
        error = %error,
        "Failed to get voice preference from PostgreSQL"
      );
      return None;
    }
  };

  if let Some(client) = get_redis_client() {
    let key = key.clone();
    let cached_name = name.clone();
    let user_id = user_id.get();

    tokio::spawn(async move {
      match client.get_multiplexed_async_connection().await {
        Ok(mut redis) => {
          if let Err(error) = redis.set_ex::<_, _, ()>(key, cached_name, 604_800).await {
            warn!(user_id, error = %error, "Failed to cache voice preference in Redis");
          }
        }
        Err(error) => warn!(user_id, error = %error, "Failed to connect to Redis"),
      }
    });
  }

  Some(name)
}

pub(super) async fn set_temp_voice(channel_id: &ChannelId, user_id: &UserId) {
  match get_redis_client() {
    Some(redis) => match redis.get_multiplexed_async_connection().await {
      Ok(mut connection) => {
        if let Err(error) = connection
          .set::<String, u64, ()>(format!("temp_voice:{channel_id}"), user_id.get())
          .await
        {
          warn!(
            channel_id = %channel_id,
            user_id = %user_id,
            error = %error,
            "Failed to set temp voice in Redis"
          );
        }
      }
      Err(error) => warn!(channel_id = %channel_id, error = %error, "Failed to connect to Redis"),
    },
    None => warn!("Redis client is not initialized"),
  }
}

pub(super) async fn get_temp_voice(channel_id: &ChannelId) -> Option<UserId> {
  match get_redis_client() {
    Some(client) => match client.get_multiplexed_async_connection().await {
      Ok(mut conn) => match conn
        .get::<_, Option<u64>>(format!("temp_voice:{channel_id}"))
        .await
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
      },
      Err(error) => {
        warn!(channel_id = %channel_id, error = %error, "Failed to connect to Redis");
        None
      }
    },
    None => {
      warn!("Redis client is not initialized");
      None
    }
  }
}

pub(super) async fn remove_temp_voice(channel_id: &ChannelId) {
  match get_redis_client() {
    Some(client) => match client.get_multiplexed_async_connection().await {
      Ok(mut conn) => {
        if let Err(error) = conn
          .del::<_, usize>(format!("temp_voice:{channel_id}"))
          .await
        {
          warn!(
            channel_id = %channel_id,
            error = %error,
            "Failed to remove temp voice registration from Redis"
          );
        }
      }
      Err(error) => warn!(channel_id = %channel_id, error = %error, "Failed to connect to Redis"),
    },
    None => warn!("Redis client is not initialized"),
  }
}
