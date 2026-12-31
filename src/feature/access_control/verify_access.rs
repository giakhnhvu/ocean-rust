use crate::feature::access_control::{get_command_weight, get_role_weight};
use serenity::all::RoleId;

pub(crate) fn verify_access(roles: &[RoleId], command: &str) -> bool {
  let command_weight = get_command_weight(command);

  roles
    .iter()
    .any(|role_id| get_role_weight(role_id) >= command_weight)
}
