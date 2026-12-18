#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/lob_fixtures.rs"]
mod fixtures;

use dual_backend::Backend;

#[tokio::test]
async fn clob_load_returns_text() {
  let backend = Backend::from_env().await;
  let [object_id, class_id, qualificator] = fixtures::clob_target(&backend);
  let attributes = fixtures::attributes(&object_id, &class_id, &qualificator);
  backend
    .session_commands(&[fixtures::clob_load(&attributes)], async |client, session| {
      let _: String = client
        .clob_load(&session.session_id, &object_id, &class_id, &qualificator)
        .await?;
      Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn blob_load_returns_base64_string() {
  let backend = Backend::from_env().await;
  let [object_id, class_id, qualificator] = fixtures::blob_target(&backend);
  let attributes = fixtures::attributes(&object_id, &class_id, &qualificator);
  backend
    .session_commands(&[fixtures::blob_load(&attributes)], async |client, session| {
      let _: String = client
        .blob_load(&session.session_id, &object_id, &class_id, &qualificator)
        .await?;
      Ok(())
    })
    .await
    .unwrap();
}
