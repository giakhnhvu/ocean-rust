use serenity::all::GuildChannel;

use crate::feature::temp_voice::repository;

pub async fn temp_voice_cd(channel: &GuildChannel) {
  repository::remove_trigger_voice(&channel.id.get()).await;
  repository::remove_temp_voice(&channel.id).await;
}
