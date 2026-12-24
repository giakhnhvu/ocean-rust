mod common;
mod database;
mod discord;
mod feature;

use common::logger::init_logger;
use feature::temp_voice::repository::init_temp_voice;


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  match dotenvy::from_filename("app.env") {
    Ok(_) => {}
    Err(e) if e.not_found() => {}
    Err(e) => return Err(e.into()),
  }

  let _guard = init_logger();

  init_temp_voice().await;

  discord::client::connect().await?;

  Ok(())
}
