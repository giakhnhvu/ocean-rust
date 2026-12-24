use serenity::all::{
  Context,
  VoiceState
};
use super::super::create_temp_voice;
use super::super::delete_temp_voice;

pub async fn temp_voice_vsu(ctx: &Context, old: &Option<VoiceState>, new: &VoiceState) {
  let old_channel_id = old.as_ref().and_then(|state| state.channel_id);

  if new.channel_id == old_channel_id {
    return;
  }

  if new.channel_id.is_some() {
    create_temp_voice::create_temp_voice(ctx, new).await;
  }

  if old_channel_id.is_some() {
    delete_temp_voice::delete_temp_voice(ctx, old).await;
  }
}
