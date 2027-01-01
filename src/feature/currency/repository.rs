use crate::database::{get_postgres_pool, get_redis_client};
use bigdecimal::BigDecimal;
use redis::AsyncCommands;
use serenity::all::UserId;
use tracing::warn;

pub(super) async fn set_currency(user_id: &UserId, amount: i128) {
  tokio::join!(
    async {
      match get_redis_client() {
        Some(client) => match client.get_multiplexed_async_connection().await {
          Ok(mut redis) => {
            if let Err(error) = redis
              .set_ex::<_, _, ()>(format!("currency:{user_id}"), amount.to_string(), 604_800)
              .await
            {
              warn!(
                user_id = %user_id,
                error = %error,
                "Failed to set currency in Redis"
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
        "INSERT INTO currency (user_id, amount)
         VALUES ($1, $2)
         ON CONFLICT (user_id)
         DO UPDATE SET amount = EXCLUDED.amount",
      )
      .bind(user_id.get() as i64)
      .bind(BigDecimal::from(amount))
      .execute(postgres)
      .await
      {
        warn!(
          user_id = %user_id,
          error = %error,
          "Failed to set currency in PostgreSQL"
        );
      }
    }
  );
}

pub(super) async fn get_currency(user_id: &UserId) -> i128 {
  let key = format!("currency:{user_id}");

  if let Some(client) = get_redis_client() {
    match client.get_multiplexed_async_connection().await {
      Ok(mut redis) => match redis.get::<_, Option<String>>(&key).await {
        Ok(Some(amount)) => match amount.parse::<i128>() {
          Ok(amount) => return amount,
          Err(error) => {
            warn!(user_id = %user_id, error = %error, "Invalid currency value in Redis")
          }
        },
        Ok(None) => {}
        Err(error) => {
          warn!(
            user_id = %user_id,
            error = %error,
            "Failed to get currency from Redis"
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
    return 0;
  };

  let amount =
    match sqlx::query_scalar::<_, BigDecimal>("SELECT amount FROM currency WHERE user_id = $1")
      .bind(user_id.get() as i64)
      .fetch_optional(postgres)
      .await
    {
      Ok(Some(amount)) => match amount.to_string().parse::<i128>() {
        Ok(amount) => amount,
        Err(error) => {
          warn!(user_id = %user_id, error = %error, "Invalid currency value in PostgreSQL");
          return 0;
        }
      },
      Ok(None) => 0,
      Err(error) => {
        warn!(
          user_id = %user_id,
          error = %error,
          "Failed to get currency from PostgreSQL"
        );
        return 0;
      }
    };

  if let Some(client) = get_redis_client() {
    let key = key.clone();
    let cached_amount = amount;
    let user_id = user_id.get();

    tokio::spawn(async move {
      match client.get_multiplexed_async_connection().await {
        Ok(mut redis) => {
          if let Err(error) = redis
            .set_ex::<_, _, ()>(key, cached_amount.to_string(), 604_800)
            .await
          {
            warn!(user_id, error = %error, "Failed to cache currency in Redis");
          }
        }
        Err(error) => warn!(user_id, error = %error, "Failed to connect to Redis"),
      }
    });
  }

  amount
}

pub(super) async fn transfer(sender: &UserId, receiver: &UserId, amount: i128) -> bool {
  let Some(postgres) = get_postgres_pool() else {
    warn!("PostgreSQL pool is not initialized");
    return false;
  };

  let transferred = match sqlx::query_scalar::<_, bool>(
    "WITH sender AS (
     UPDATE currency
         SET amount = amount - $3
         WHERE user_id = $1 AND amount >= $3
         RETURNING user_id
     ),
     receiver AS (
         INSERT INTO currency (user_id, amount)
             SELECT $2, $3 FROM sender
             ON CONFLICT (user_id)
                 DO UPDATE SET amount = currency.amount + EXCLUDED.amount
             RETURNING user_id
     )
     SELECT EXISTS (SELECT 1 FROM receiver)",
  )
  .bind(sender.get() as i64)
  .bind(receiver.get() as i64)
  .bind(BigDecimal::from(amount))
  .fetch_one(postgres)
  .await
  {
    Ok(transferred) => transferred,
    Err(error) => {
      warn!(
        user_id = %sender,
        error = %error,
        "Failed to transfer currency in PostgreSQL"
      );
      return false;
    }
  };

  if transferred && let Some(client) = get_redis_client() {
    let keys = [format!("currency:{sender}"), format!("currency:{receiver}")];
    let user_id = sender.get();

    tokio::spawn(async move {
      match client.get_multiplexed_async_connection().await {
        Ok(mut redis) => {
          if let Err(error) = redis.del::<_, ()>(&keys[..]).await {
            warn!(
              user_id,
              error = %error,
              "Failed to invalidate currency cache after transfer"
            );
          }
        }
        Err(error) => warn!(
          user_id,
          error = %error,
          "Failed to connect to Redis after transfer"
        ),
      }
    });
  }

  transferred
}
