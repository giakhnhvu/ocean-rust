mod common;
mod database;
mod discord;
mod feature;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  match dotenvy::from_filename("app.env") {
    Ok(_) => {}
    Err(e) if e.not_found() => {}
    Err(e) => return Err(e.into()),
  }

  let _guard = common::init_logger();

  tokio::join!(
    database::create_postgres_pool(),
    database::create_redis_client()
  );

  let (discord, access_control, currency, temp_voice) = tokio::join!(
    discord::command::init(),
    feature::access_control::init(),
    feature::currency::init(),
    feature::temp_voice::init(),
  );

  for result in [discord, access_control, currency, temp_voice] {
    if let Err(error) = result {
      tracing::error!(error = %error, "Initialization failed");
      std::process::exit(1);
    }
  }

  if let Err(error) = discord::client::connect().await {
    tracing::error!(error = %error, "Discord client stopped");
    std::process::exit(1);
  }

  Ok(())
}
