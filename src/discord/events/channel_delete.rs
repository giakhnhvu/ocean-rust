use serenity::all::GuildChannel;

use crate::feature::temp_voice;

pub(in crate::discord) async fn channel_delete(channel: &GuildChannel) {
  temp_voice::temp_voice_cd(channel).await;
}
