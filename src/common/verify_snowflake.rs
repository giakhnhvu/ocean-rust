pub(crate) fn verify_snowflake(id: &str) -> bool {
  (17..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}
