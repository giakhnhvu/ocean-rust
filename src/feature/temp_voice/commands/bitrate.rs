use super::super::verify_ownership;
use serenity::all::{Colour, Context, CreateEmbed, CreateMessage, EditChannel, Message};
use tracing::error;

pub(crate) async fn bitrate(ctx: &Context, message: &Message, prefix: &str, args: &[&str]) {
  let Some(new_bitrate) = args
    .first()
    .and_then(|arg| arg.parse::<u16>().ok())
    .filter(|bitrate| (8..=384).contains(bitrate))
  else {
    if let Err(error) = message
      .channel_id
      .send_message(
        &ctx.http,
        CreateMessage::new()
          .embed(
            CreateEmbed::new()
              .description(format!(
                "> **Cách dùng:** `{prefix} {{b/bitrate}} {{bitrate}}`\n\
              - Ví dụ:\n\
              > `{prefix} b 64`\n\
              > `{prefix} bitrate 64`\n\
              > Bitrate phòng sẽ được đổi thành **64** kbps.\n\
              - Lưu ý:\n\
              > Bitrate chỉ được phép nằm trong khoảng __8–384 kbps__."
              ))
              .colour(Colour::from_rgb(251, 235, 218)),
          )
          .reference_message(message),
      )
      .await
    {
      error!(error = %error, "Failed to send message");
    };
    return;
  };

  let Some(channel_id) = verify_ownership(ctx, message).await else {
    return;
  };

  match channel_id
    .edit(
      &ctx.http,
      EditChannel::new().bitrate(1000 * u32::from(new_bitrate)),
    )
    .await
  {
    Ok(_) => {
      if let Err(error) = message
        .channel_id
        .send_message(
          &ctx.http,
          CreateMessage::new()
            .embed(
              CreateEmbed::new()
                .description(format!(
                  "> Đã đổi bitrate phòng thành: **{new_bitrate} kbps**"
                ))
                .colour(Colour::from_rgb(251, 235, 218)),
            )
            .reference_message(message),
        )
        .await
      {
        error!(error = %error, "Failed to send message");
      };
    }
    Err(error) => error!(error = %error, "Failed to edit channel"),
  }
}
