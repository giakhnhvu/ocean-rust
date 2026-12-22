mod discord;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  match dotenvy::from_filename("app.env") {
    Ok(_) => {}
    Err(e) if e.not_found() => {}
    Err(e) => return Err(e.into()),
  }

  discord::client::connect().await?;

  Ok(())
}
