use serenity::all::{
  Context,
  VoiceState,
  ChannelId,
  ChannelType,
  CreateChannel
};
use tracing::error;
use super::repository;

pub(super) async fn create_temp_voice(ctx: &Context, new: &VoiceState) {
  let (Some(guild_id), Some(trigger_id)) = (new.guild_id, new.channel_id) else {
    return;
  };

  let Some(category_id) = repository::get_trigger_voice(trigger_id.get()).await else {
    return;
  };

  let user_id = new.user_id;

  let member = match guild_id.member(&ctx.http, user_id).await {
    Ok(member) => member,
    Err(error) => {
      tracing::warn!(
        user_id = user_id.get(),
        error = %error,
        "Failed to retrieve guild member"
      );
      return;
    }
  };

  let name = repository::get_voice_pref(user_id.get()).await
    .or_else(|| member.nick.clone())
    .unwrap_or_else(|| member.user.global_name
      .clone()
      .unwrap_or_else(|| member.user.name.clone()));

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

  if !repository::set_temp_voice(channel.id.get(), user_id.get()).await {
    let _ = channel.id.delete(&ctx.http).await;
    return;
  }

  if let Err(error) = guild_id.move_member(
    &ctx.http,
    user_id,
    channel.id,
  ).await {
    error!(
      channel_id = channel.id.get(),
      user_id = user_id.get(),
      error = %error,
      "Failed to move member into temporary voice channel"
    );

    let _ = channel.id.delete(&ctx.http).await;
    repository::remove_temp_voice(channel.id.get()).await;
  }
}
