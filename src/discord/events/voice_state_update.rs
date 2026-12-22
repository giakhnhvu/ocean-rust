use serenity::all::{Context, VoiceState};

pub async fn voice_state_update(_ctx: Context, _old: Option<VoiceState>, new: VoiceState) {
  let Some(member) = new.member.as_ref() else {
    return;
  };

  if member.user.bot ||member.user.system {
    return;
  }
}
