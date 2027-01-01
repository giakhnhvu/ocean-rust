use super::super::{config::get_currency_config, repository::get_currency};
use crate::{common::verify_snowflake, feature::access_control::verify_access};
use serenity::all::{
  Colour, Context, CreateAllowedMentions, CreateEmbed, CreateMessage, Message, UserId,
};
use tracing::error;

pub(super) async fn cash(ctx: &Context, message: &Message, args: &[&str]) {
  let target_id = if message
    .member
    .as_ref()
    .is_some_and(|member| verify_access(&member.roles, "cash"))
  {
    args
      .first()
      .map(|id| id.chars().filter(char::is_ascii_digit).collect::<String>())
      .filter(|id| verify_snowflake(id))
      .and_then(|id| id.parse::<UserId>().ok())
      .unwrap_or(message.author.id)
  } else {
    message.author.id
  };

  let amount = get_currency(&target_id).await;

  if let Err(error) = message
    .channel_id
    .send_message(
      &ctx.http,
      CreateMessage::new()
        .embed(
          CreateEmbed::new()
            .description(format!(
              "> Số dư hiện có: **{}** {}",
              amount,
              get_currency_config("icon").unwrap_or_default()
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
