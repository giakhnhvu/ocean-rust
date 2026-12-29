use redis::Client;
use std::{env, sync::OnceLock, time::Duration};
use tokio::time::sleep;
use tracing::{error, info, warn};

static REDIS: OnceLock<Client> = OnceLock::new();

pub(crate) async fn create_redis_client() {
  let redis_url = match env::var("REDIS_URL") {
    Ok(url) => url,
    Err(error) => {
      error!(error = %error, "Missing Redis REDIS_URL");
      return;
    }
  };

  let client = match Client::open(format!("{}/0", redis_url.trim_end_matches("/"))) {
    Ok(client) => client,
    Err(error) => {
      error!(error = %error, "Invalid Redis client configuration");
      return;
    }
  };

  loop {
    match client.get_multiplexed_async_connection().await {
      Ok(_) => {
        if REDIS.set(client).is_ok() {
          info!("Redis connected");
        }
        return;
      }
      Err(error) => {
        warn!(error = %error, "Redis unavailable");
        sleep(Duration::from_secs(20)).await;
      }
    }
  }
}

pub(crate) fn get_redis_client() -> Option<&'static Client> {
  REDIS.get()
}
