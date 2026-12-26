use redis::{
  aio::MultiplexedConnection,
  Client,
  ErrorKind::InvalidClientConfig,
  RedisResult
};
use std::env;

pub(crate) async fn create_redis_client(database: u8) -> RedisResult<MultiplexedConnection> {
  let redis_url = env::var("REDIS_URL")
    .map_err(|error| redis::RedisError::from((
      InvalidClientConfig,
      "REDIS_URL is missing or inaccessible",
      error.to_string(),
    )))?;

  let client = Client::open(format!(
    "{}/{database}",
    redis_url.trim_end_matches("/")
  ))?;

  client.get_multiplexed_async_connection().await
}
