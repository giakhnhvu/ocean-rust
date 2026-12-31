use super::super::repository::transfer;
use crate::common::verify_snowflake;
use serenity::all::{
  Colour, Context, CreateAllowedMentions, CreateEmbed, CreateMessage, Message, UserId,
};
use tracing::error;

async fn give_guide(ctx: &Context, prefix: &str, message: &Message) {
  if let Err(error) = message
    .channel_id
    .send_message(
      &ctx.http,
      CreateMessage::new()
        .embed(
          CreateEmbed::new()
            .description(format!(
              "> **Cách dùng:** `{prefix} {{g/give}} {{thành viên}} {{số lượng}}`\n\
              - Ví dụ:\n\
              > `{prefix} g` 1513994973325033633 100\n\
              > `{prefix} give` <@1513994973325033633>\n\
              > Thành viên <@1513994973325033633> sẽ nhận đc 100 currency.\n\
              - Lưu ý:\n\
              > Không thể chuyển khoản cho chính bản thân."
            ))
            .colour(Colour::from_rgb(251, 235, 218)),
        )
        .allowed_mentions(CreateAllowedMentions::new().replied_user(true))
        .reference_message(message),
    )
    .await
  {
    error!(error = %error, "Failed to send message");
  };
}

async fn reject_self_transfer(ctx: &Context, message: &Message) {
  if let Err(error) = message
    .channel_id
    .send_message(
      &ctx.http,
      CreateMessage::new()
        .embed(
          CreateEmbed::new()
            .description("> Bạn không thể chuyển khoản cho chính bản thân.")
            .colour(Colour::from_rgb(251, 235, 218)),
        )
        .allowed_mentions(CreateAllowedMentions::new().replied_user(true))
        .reference_message(message),
    )
    .await
  {
    error!(error = %error, "Failed to send message");
  };
}

async fn insufficient_balance(ctx: &Context, message: &Message) {
  if let Err(error) = message
    .channel_id
    .send_message(
      &ctx.http,
      CreateMessage::new()
        .embed(
          CreateEmbed::new()
            .description("> Số dư trong tài khoản không đủ để thực hiện giao dịch này.")
            .colour(Colour::from_rgb(251, 235, 218)),
        )
        .allowed_mentions(CreateAllowedMentions::new().replied_user(true))
        .reference_message(message),
    )
    .await
  {
    error!(error = %error, "Failed to send message");
  };
}

pub(super) async fn give(ctx: &Context, message: &Message, prefix: &str, args: &[&str]) {
  let (Some(target_id), Some(amount)) = (
    args
      .first()
      .map(|id| id.chars().filter(char::is_ascii_digit).collect::<String>())
      .filter(|id| verify_snowflake(id))
      .and_then(|id| id.parse::<UserId>().ok()),
    args
      .get(1)
      .and_then(|amount| amount.parse::<i64>().ok())
      .filter(|amount| *amount > 0),
  ) else {
    give_guide(ctx, prefix, message).await;
    return;
  };

  if target_id == message.author.id {
    reject_self_transfer(ctx, message).await;
    return;
  }

  if !transfer(&message.author.id, &target_id, amount).await {
    insufficient_balance(ctx, message).await;
  }
}
