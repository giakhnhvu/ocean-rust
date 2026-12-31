use crate::feature::temp_voice;
use serenity::all::GuildChannel;

pub(in crate::discord) async fn channel_delete(channel: &GuildChannel) {
  temp_voice::temp_voice_cd(channel).await;
}
