use serenity::all::{Context, Ready};
use tracing::info;

pub(in crate::discord) fn ready(_: &Context, ready: &Ready) {
  info!("Logged in as {}", ready.user.name);
}
