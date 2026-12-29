use super::{get_temp_voice, resolve_voice_channel};
use serenity::all::{ChannelId, Colour, Context, CreateEmbed, CreateMessage, Message};
use tracing::error;

pub(super) async fn verify_ownership(ctx: &Context, message: &Message) -> Option<ChannelId> {
  let Some(channel_id) = resolve_voice_channel(ctx, message) else {
    if let Err(error) = message
      .channel_id
      .send_message(
        &ctx.http,
        CreateMessage::new()
          .embed(
            CreateEmbed::new()
              .description("> Bạn cần ở trong phòng tự tạo để có thể sử dụng lệnh")
              .colour(Colour::from_rgb(251, 235, 218)),
          )
          .reference_message(message),
      )
      .await
    {
      error!(error = %error, "Failed to send message");
    }
    return None;
  };

  if !get_temp_voice(&channel_id)
    .await
    .is_some_and(|owner_id| owner_id == message.author.id)
  {
    if let Err(error) = message
      .channel_id
      .send_message(
        &ctx.http,
        CreateMessage::new()
          .embed(
            CreateEmbed::new()
              .description("> Bạn cần phải là chủ phòng để có thể sử dụng lệnh")
              .colour(Colour::from_rgb(251, 235, 218)),
          )
          .reference_message(message),
      )
      .await
    {
      error!(error = %error, "Failed to send message");
    }
    return None;
  }

  Some(channel_id)
}
