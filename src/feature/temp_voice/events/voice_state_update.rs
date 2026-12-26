use serenity::all::{
  Context,
  VoiceState
};
use crate::feature::temp_voice;

pub(crate) async fn temp_voice_vsu(ctx: &Context, old: Option<&VoiceState>, new: &VoiceState) {
  let old_channel_id = old.and_then(|state| state.channel_id);

  if new.channel_id == old_channel_id {
    return;
  }

  if new.channel_id.is_some() {
    temp_voice::create_temp_voice(ctx, new).await;
  }

  if old_channel_id.is_some() {
    temp_voice::delete_temp_voice(ctx, old).await;
  }
}
