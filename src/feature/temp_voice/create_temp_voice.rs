use serenity::all::{
  Context,
  VoiceState,
  ChannelId,
  ChannelType,
  CreateChannel,
};
use tracing::{
  warn,
  error,
};

use super::repository;

pub(super) async fn create_temp_voice(ctx: &Context, new: &VoiceState) {
  let (Some(guild_id), Some(trigger_id)) = (&new.guild_id, &new.channel_id) else {
    return;
  };

  let Some(category_id) = repository::get_trigger_voice(trigger_id).await else {
    return;
  };

  let user_id = &new.user_id;

  let member = match guild_id.member(&ctx.http, user_id).await {
    Ok(member) => member,
    Err(error) => {
      warn!(
        user_id = user_id.get(),
        error = %error,
        "Failed to retrieve guild member"
      );
      return;
    }
  };

  let name = repository::get_voice_pref(user_id).await
    .or_else(|| member.nick)
    .unwrap_or_else(|| {
      member.user.global_name
        .unwrap_or_else(|| member.user.name)
    });

  let channel = match guild_id.create_channel(
    &ctx.http,
    CreateChannel::new(name)
      .kind(ChannelType::Voice)
      .category(ChannelId::new(category_id)),
  ).await {
    Ok(channel) => channel,
    Err(error) => {
      error!(
        user_id = user_id.get(),
        error = %error,
        "Failed to create temporary voice channel"
      );
      return;
    }
  };

  repository::set_temp_voice(&channel.id, user_id).await;

  if let Err(error) = guild_id
    .move_member(&ctx.http, user_id, channel.id)
    .await
  {
    error!(
      channel_id = channel.id.get(),
      user_id = user_id.get(),
      error = %error,
      "Failed to move member into temporary voice channel"
    );

    if let Err(error) = channel.id.delete(&ctx.http).await {
      error!(
        channel_id = channel.id.get(),
        error = %error,
        "Failed to delete temporary voice channel"
      );
    };
  };
}
