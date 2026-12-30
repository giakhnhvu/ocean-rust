use super::super::verify_ownership;
use crate::common::verify_snowflake;
use serenity::all::{
  Colour, Context, CreateAllowedMentions, CreateEmbed, CreateMessage, Message, UserId,
};
use tracing::error;

pub(crate) async fn kick(ctx: &Context, message: &Message, prefix: &str, args: &[&str]) {
  let Some(target_id) = args
    .first()
    .map(|id| id.chars().filter(char::is_ascii_digit).collect::<String>())
    .filter(|id| verify_snowflake(id))
    .and_then(|id| id.parse::<UserId>().ok())
  else {
    if let Err(error) = message
      .channel_id
      .send_message(
        &ctx.http,
        CreateMessage::new()
          .embed(
            CreateEmbed::new()
              .description(format!(
                "> **Cách dùng:** `{prefix} {{k/kick}} {{thành viên}}`\n\
              - Ví dụ:\n\
              > `{prefix} k` 1513994973325033633\n\
              > `{prefix} kick` <@1513994973325033633>\n\
              > Thành viên <@1513994973325033633> sẽ lập tức bị đuổi khỏi phòng."
              ))
              .colour(Colour::from_rgb(251, 235, 218)),
          )
          .allowed_mentions(CreateAllowedMentions::new().users([message.author.id]))
          .reference_message(message),
      )
      .await
    {
      error!(error = %error, "Failed to send message");
    };
    return;
  };

  let (Some(guild_id), Some(channel_id)) = (message.guild_id, verify_ownership(ctx, message).await)
  else {
    return;
  };

  if !ctx
    .cache
    .guild(guild_id)
    .and_then(|guild| {
      guild
        .voice_states
        .get(&target_id)
        .and_then(|state| state.channel_id)
    })
    .is_some_and(|target_channel_id| target_channel_id == channel_id)
  {
    if let Err(error) = message
      .channel_id
      .send_message(
        &ctx.http,
        CreateMessage::new()
          .embed(
            CreateEmbed::new()
              .description(format!(
                "> Thành viên <@{target_id}> cần ở cùng phòng với bạn."
              ))
              .colour(Colour::from_rgb(251, 235, 218)),
          )
          .allowed_mentions(CreateAllowedMentions::new().users([message.author.id]))
          .reference_message(message),
      )
      .await
    {
      error!(error = %error, "Failed to send message");
    };
    return;
  }

  if let Err(error) = guild_id.disconnect_member(&ctx.http, target_id).await {
    error!(error = %error, "Failed to disconnect member");
    return;
  }

  if let Err(error) = message
    .channel_id
    .send_message(
      &ctx.http,
      CreateMessage::new()
        .embed(
          CreateEmbed::new()
            .description(format!("> Đã đuổi thành viên <@{target_id}> khỏi phòng."))
            .colour(Colour::from_rgb(251, 235, 218)),
        )
        .allowed_mentions(CreateAllowedMentions::new().users([message.author.id]))
        .reference_message(message),
    )
    .await
  {
    error!(error = %error, "Failed to send message");
  };
}
