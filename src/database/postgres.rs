use sqlx::{
  PgPool,
  postgres::PgPoolOptions
};
use std::{
  env,
  sync::OnceLock,
  time::Duration
};
use tokio::time::sleep;
use tracing::{
  error,
  info,
  warn
};

static POSTGRES: OnceLock<PgPool> = OnceLock::new();

pub(crate) async fn create_postgres_pool() {
  let database_url = match env::var("DATABASE_URL") {
    Ok(url) => url,
    Err(error) => {
      error!("PostgreSQL: missing DATABASE_URL: {error}");
      return;
    }
  };

  loop {
    match PgPoolOptions::new()
      .max_connections(10)
      .min_connections(2)
      .acquire_timeout(Duration::from_secs(5))
      .connect(&database_url)
      .await
    {
      Ok(pool) => {
        if POSTGRES.set(pool).is_ok() {
          info!("PostgreSQL connected");
        }

        return;
      }

      Err(error) => {
        warn!("PostgreSQL unavailable: {error}");
        sleep(Duration::from_secs(20)).await;
      }
    }
  }
}

pub(crate) fn get_postgres_pool() -> Option<&'static PgPool> {
  POSTGRES.get()
}
