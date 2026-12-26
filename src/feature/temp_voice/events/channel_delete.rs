use serenity::all::GuildChannel;
use tokio::join;

use crate::feature::temp_voice::repository;

pub(crate) async fn temp_voice_cd(channel: &GuildChannel) {
  let channel_id = channel.id.get();
  join!(
    repository::remove_trigger_voice(&channel_id),
    repository::remove_temp_voice(&channel.id)
  );
}
