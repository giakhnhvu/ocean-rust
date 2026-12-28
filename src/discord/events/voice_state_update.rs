use serenity::all::{Context, VoiceState};

use crate::feature::temp_voice::temp_voice_vsu;

pub(in crate::discord) async fn voice_state_update(
  ctx: &Context,
  old: Option<&VoiceState>,
  new: &VoiceState,
) {
  let Some(member) = new.member.as_ref() else {
    return;
  };

  if member.user.bot || member.user.system {
    return;
  }

  temp_voice_vsu(ctx, old, new).await;
}
