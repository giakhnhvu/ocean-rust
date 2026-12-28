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

  let _guard = common::logger::init_logger();

  discord::commands::initialize().await?;

  tokio::spawn(async {
    database::create_postgres_pool().await;
  });

  feature::temp_voice::initialize().await?;

  if let Err(error) = discord::client::connect().await {
    tracing::error!("Discord client stopped: {error}");
    std::process::exit(1);
  }

  Ok(())
}
