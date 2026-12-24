use std::collections::HashMap;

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

  feature::temp_voice::init::initialize().await?;

  discord::client::connect().await?;

  Ok(())
}
