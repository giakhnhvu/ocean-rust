use std::env;
use redis::aio::MultiplexedConnection;
use redis::Client;

pub async fn create_redis_client(database: u8) -> redis::RedisResult<MultiplexedConnection> {
  let redis_url = env::var("REDIS_URL")
    .expect("REDIS_URL must be set");

  let client = Client::open(format!(
    "{}/{database}",
    redis_url.trim_end_matches("/")
  ))?;

  client.get_multiplexed_async_connection().await
}
