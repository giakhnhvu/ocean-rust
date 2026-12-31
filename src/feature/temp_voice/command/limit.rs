use super::super::verify_ownership;
use serenity::all::{Colour, Context, CreateEmbed, CreateMessage, EditChannel, Message};
use tracing::error;

pub(super) async fn limit(ctx: &Context, message: &Message, prefix: &str, args: &[&str]) {
  let Some(new_limit) = args
    .first()
    .and_then(|arg| arg.parse::<u16>().ok())
    .filter(|limit| (0..=99).contains(limit))
  else {
    if let Err(error) = message
      .channel_id
      .send_message(
        &ctx.http,
        CreateMessage::new()
          .embed(
            CreateEmbed::new()
              .description(format!(
                "> **Cách dùng:** `{prefix} {{l/limit}} {{giới hạn}}`\n\
              - Ví dụ:\n\
              > `{prefix} l 5`\n\
              > `{prefix} limit 5`\n\
              > Giới hạn phòng sẽ được đổi thành **5 thành viên**.\n\
              - Lưu ý:\n\
              > Giới hạn chỉ được phép nằm trong khoảng __0–99__**."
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
      EditChannel::new().user_limit(u32::from(new_limit)),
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
                  "> Đã đổi giới hạn phòng thành: **{}** thành viên.",
                  if new_limit == 0 {
                    "Không giới hạn".to_string()
                  } else {
                    new_limit.to_string()
                  }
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
