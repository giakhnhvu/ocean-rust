use super::super::repository;
use serenity::all::GuildChannel;

pub(crate) async fn temp_voice_cd(channel: &GuildChannel) {
  let channel_id = channel.id.get();
  repository::remove_trigger_voice(&channel_id);
  repository::remove_temp_voice(&channel.id).await;
}
