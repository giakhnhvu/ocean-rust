use serenity::all::GuildChannel;

use crate::feature::temp_voice;

pub async fn channel_delete(channel: &GuildChannel) {
  temp_voice::temp_voice_cd(channel).await;
}
