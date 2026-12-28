use serenity::all::{ChannelId, ChannelType, Context, Message};

pub(super) fn resolve_voice_channel(ctx: &Context, message: &Message) -> Option<ChannelId> {
  let guild_id = message.guild_id?;
  let guild = ctx.cache.guild(guild_id)?;

  if guild
    .channels
    .get(&message.channel_id)
    .is_some_and(|channel| channel.kind == ChannelType::Voice)
  {
    return Some(message.channel_id);
  }

  guild.voice_states.get(&message.author.id)?.channel_id
}
