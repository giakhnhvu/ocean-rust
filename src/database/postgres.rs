use sqlx::{
  PgPool,
  postgres::{PgConnectOptions, PgPoolOptions},
};
use std::{env, str::FromStr, sync::OnceLock, time::Duration};
use tokio::time::sleep;
use tracing::{error, info, warn};

static POSTGRES: OnceLock<PgPool> = OnceLock::new();

pub(crate) async fn create_postgres_pool() {
  let database_url = match env::var("POSTGRES_URL") {
    Ok(url) => url,
    Err(error) => {
      error!(error = %error, "Missing PostgreSQL POSTGRES_URL");
      return;
    }
  };

  let connect_options = match PgConnectOptions::from_str(&database_url) {
    Ok(options) => options,
    Err(error) => {
      error!(error = %error, "Invalid PostgreSQL connection configuration");
      return;
    }
  };

  loop {
    match PgPoolOptions::new()
      .max_connections(10)
      .min_connections(2)
      .acquire_timeout(Duration::from_secs(5))
      .connect_with(connect_options.clone())
      .await
    {
      Ok(pool) => {
        if POSTGRES.set(pool).is_ok() {
          info!("PostgreSQL connected");
        }

        return;
      }

      Err(error) => {
        warn!(error = %error, "PostgreSQL unavailable");
        sleep(Duration::from_secs(20)).await;
      }
    }
  }
}

pub(crate) fn get_postgres_pool() -> Option<&'static PgPool> {
  POSTGRES.get()
}
