use as2mca_api::responses::{
  Control, ControlType, Direction, Method, MethodParameter, MethodType, MethodVariable, ReferenceType,
};

#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/method_fixtures.rs"]
mod fixtures;

use dual_backend::Backend;

#[tokio::test]
async fn class_methods_and_metadata() {
  Backend::from_env()
    .await
    .session_commands(&fixtures::COMMANDS, async |client, session| {
      let session_id = &session.session_id;
      let methods: Vec<Method> = client.class_methods_get(session_id, "AC_FIN").await?;
      for method in methods {
        let _: (&str, &str, MethodType, &str, &str, u8, &str, Option<u8>) = (
          &method.name,
          &method.short_name,
          method.r#type,
          &method.form_class_id,
          &method.properties,
          method.distance,
          &method.callable_short_name,
          method.user_driven,
        );
        let _: Option<String> = client.method_client_script_get(session_id, method.id).await?;
        let controls: Vec<Control> = client
          .method_controls_get(session_id, method.form_id.unwrap_or(method.id))
          .await?;
        for control in controls {
          let _: (i64, i64, ControlType, i32, i32, u32, u32, i32, u32, Option<i64>) = (
            control.id,
            control.method_id,
            control.control,
            control.top,
            control.left,
            control.height,
            control.width,
            control.tab_index,
            control.position,
            control.depend,
          );
        }
        let parameters: Vec<MethodParameter> = client.method_parameters_get(session_id, method.id).await?;
        for parameter in parameters {
          let _: (&str, &str, u32, ReferenceType, Direction, Option<i64>, Option<&str>) = (
            &parameter.short_name,
            &parameter.class_id,
            parameter.position,
            parameter.reference_type,
            parameter.direction,
            parameter.view_id,
            parameter.default_value.as_deref(),
          );
        }
        let variables: Vec<MethodVariable> = client.method_variables_get(session_id, method.id).await?;
        for variable in variables {
          let _: (&str, &str, u32, ReferenceType) = (
            &variable.short_name,
            &variable.class_id,
            variable.position,
            variable.reference_type,
          );
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}
