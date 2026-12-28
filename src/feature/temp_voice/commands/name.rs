use serenity::all::{Colour, Context, CreateEmbed, CreateMessage, EditChannel, Message};
use tracing::error;

use super::super::repository::set_voice_pref;
use super::super::{resolve_voice_channel, verify_ownership};

pub(crate) async fn name(ctx: &Context, message: &Message, prefix: &str, args: &[&str]) {
  let Some(channel_id) = &resolve_voice_channel(ctx, message) else {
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
          .reference_message(&message.clone()),
      )
      .await
    {
      error!("Failed to send message: {error}");
    }
    return;
  };

  if !verify_ownership(channel_id, &message.author.id).await {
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
          .reference_message(&message.clone()),
      )
      .await
    {
      error!("Failed to send message: {error}");
    }
    return;
  }

  let new_name = args.join(" ");
  if new_name.is_empty() || new_name.chars().count() > 100 {
    if let Err(error) = message
      .channel_id
      .send_message(
        &ctx.http,
        CreateMessage::new()
          .embed(
            CreateEmbed::new()
              .description(format!(
                "> **Cách dùng:** `{prefix} {{n/name}} {{tên phòng}}`\n\
              - Ví dụ:\n\
              > `{prefix} n Phòng học 101`\n\
              > `{prefix} name Phòng học 101`\n\
              > Tên phòng sẽ được đổi thành **Phòng học 101**.\n\
              - Lưu ý:\n\
              > Tên phòng chỉ được phép chứa tối đa __100 ký tự__.\n\
              > Tên phòng chỉ được phép đổi tối đa __2 lần mỗi 10 phút__."
              ))
              .colour(Colour::from_rgb(251, 235, 218)),
          )
          .reference_message(&message.clone()),
      )
      .await
    {
      error!("Failed to send message: {error}");
    }
    return;
  }

  let user_id = message.author.id.clone();
  let voice_pref_name = new_name.clone();
  tokio::spawn(async move {
    set_voice_pref(&user_id, &voice_pref_name).await;
  });

  match channel_id
    .edit(&ctx.http, EditChannel::new().name(&new_name))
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
                .description(format!("> Đã đổi tên phòng thành: **{new_name}**"))
                .colour(Colour::from_rgb(251, 235, 218)),
            )
            .reference_message(&message.clone()),
        )
        .await
      {
        error!("Failed to send message: {error}");
      }
    }
    Err(error) => error!("Failed to edit channel: {error}"),
  }
}
