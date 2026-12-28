use super::get_temp_voice;
use serenity::all::{ChannelId, UserId};

pub(super) async fn verify_ownership(channel_id: &ChannelId, user_id: &UserId) -> bool {
  get_temp_voice(channel_id)
    .await
    .is_some_and(|owner_id| owner_id == *user_id)
}
