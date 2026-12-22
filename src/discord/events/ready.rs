use serenity::all::{Ready};

pub async fn on_ready(ready: Ready) {
  println!("{} is online!", ready.user.name);
}
