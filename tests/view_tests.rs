use as2mca_api::{
  error::Error,
  requests::ViewDataGetCancelable,
  responses::{Align, Column, ColumnBase, Invisible, Logging, Row, RowItem, View},
};
use rstest::rstest;

#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/view_fixtures.rs"]
mod fixtures;

use dual_backend::Backend;

#[rstest]
#[case("USER")]
#[case("CL_ORG")]
#[case("CL_PRIV")]
#[case("DOCUMENT")]
#[tokio::test]
async fn class_views_and_columns(#[case] class_id: &str) {
  let class_attributes = [("ClassID", class_id)];
  Backend::from_env()
    .await
    .session_commands(&fixtures::view_metadata(&class_attributes), async |client, session| {
      let views: Vec<View> = client.class_views_get(&session.session_id, class_id).await?;
      for view in views {
        let _: (&str, &str, &str) = (&view.name, &view.short_name, &view.properties);
        let _: (bool, bool, bool) = (view.is_default, view.to_printer, view.to_file);
        let _: (u8, u8) = (view.distance, view.object_rights);
        let _: Option<i64> = view.source_id;
        let _: Option<&str> = view.order_by.as_deref();
        let columns: Vec<Column> = client.view_columns_get(&session.session_id, view.id).await?;
        for column in columns {
          let _: (&str, u32, Align, u32, &str, &str, ColumnBase, bool, Invisible, bool) = (
            &column.name,
            column.width,
            column.align,
            column.position,
            &column.qual,
            &column.alias,
            column.base,
            column.is_sizeable,
            column.is_invisible,
            column.ability_perform_operation,
          );
          let _: Option<bool> = column.is_editable;
          let _: Option<bool> = column.is_cell_style;
          let _: Option<&str> = column.target_class_id.as_deref();
          let _: Option<u8> = column.reference_type;
          let _: Option<Logging> = column.logging;
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn user_view_rows() {
  Backend::from_env()
    .await
    .session_commands(&fixtures::user_view_data(), async |client, session| {
      let views: Vec<View> = client.class_views_get(&session.session_id, "USER").await?;
      let view = views
        .iter()
        .find(|view| view.is_default)
        .or_else(|| views.first())
        .ok_or_else(|| Error::UnexpectedResponse {
          expected: "a USER view for ViewDataGetCancelable".into(),
          actual: "ClassViewsGet returned no USER views".into(),
        })?;
      let rows: Vec<Row> = client
        .view_data_get_cancelable(&ViewDataGetCancelable {
          session_id: &session.session_id,
          view_short_name: &view.short_name,
          class_id: "USER",
          ..Default::default()
        })
        .await?;
      for Row { row_item } in rows {
        for RowItem { column_name, value } in row_item {
          let _: (&str, &str) = (&column_name, &value);
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}
