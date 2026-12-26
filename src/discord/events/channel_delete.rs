use serenity::all::GuildChannel;

use crate::feature::temp_voice::events::channel_delete;

pub async fn channel_delete(channel: &GuildChannel) {
  channel_delete::temp_voice_cd(channel).await;
}
