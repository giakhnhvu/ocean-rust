use serenity::all::{
  Context,
  VoiceState
};
use super::super::super::feature::temp_voice::events::voice_state_update::temp_voice_vsu;

pub async fn voice_state_update(ctx: &Context, old: &Option<VoiceState>, new: &VoiceState) {
  let Some(member) = new.member.as_ref() else {
    return;
  };

  if member.user.bot || member.user.system {
    return;
  }

  temp_voice_vsu(ctx, old, new).await;
}
