#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/debug_fixtures.rs"]
mod fixtures;

use dual_backend::Backend;

#[tokio::test]
async fn debug_text_from_session_pipe() {
  Backend::from_env()
    .await
    .session_commands(&[fixtures::PIPE_TEXT], async |client, session| {
      let _: String = client
        .pipe_text_get(&session.session_id, &session.debug_pipe_name)
        .await?;
      Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn debug_text_in_direction_b() {
  Backend::from_env()
    .await
    .session_commands(&[fixtures::DEBUG_TEXT], async |client, session| {
      let _: String = client.debug_text_get(&session.session_id, "B").await?;
      Ok(())
    })
    .await
    .unwrap();
}
