//! `cargo run --example view` — первые пять строк `::[USER].[VW_CRIT_USER]`.
//! `cargo run --example view -- <class_id> <view_short_name> <sum_column> <group_column>` — суммы по группам.

use as2mca_api::client::Client;
use as2mca_api::requests::{
  GroupColumn, GroupColumns, SumColumn, SumColumns, ViewDataGetCancelable, ViewDataSumColumnsGetCancelable,
};
use as2mca_api::responses::Session;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<_> = std::env::args().skip(1).collect();
  if !matches!(args.len(), 0 | 4) {
    return Err("Использование: view [<class_id> <view_short_name> <sum_column> <group_column>]".into());
  }

  let api_url = std::env::var("AS2MCA_API_URL").unwrap_or_else(|_| "http://localhost:3000/platform2mca/".to_string());
  let username = std::env::var("AS2MCA_API_USERNAME").unwrap_or_else(|_| "test".to_string());
  let password = std::env::var("AS2MCA_API_PASSWORD").unwrap_or_else(|_| "test".to_string());

  // Создаём клиент
  let client = Client::new(api_url)?;

  // Basic‑аутентификация и активация сессии
  client.authbasic(&username, &password).await?;
  let Session { ref session_id, .. } = client.session_init(None).await?;

  let rows = if let [class_id, view_short_name, sum_column, group_column] = args.as_slice() {
    client
      .view_data_sum_columns_get_cancelable(&ViewDataSumColumnsGetCancelable {
        session_id: Some(session_id),
        class_id: Some(class_id),
        view_short_name: Some(view_short_name),
        group_by: Some(group_column),
        use_archive_view: Some(false),
        sum_columns: Some(SumColumns {
          columns: vec![SumColumn {
            name_in_view: Some(sum_column),
            name_in_select: Some("TOTAL"),
            ..Default::default()
          }],
        }),
        group_columns: Some(GroupColumns {
          columns: vec![GroupColumn {
            name_in_view: Some(group_column),
            name_in_select: Some(group_column),
          }],
        }),
        ..Default::default()
      })
      .await
  } else {
    client
      .view_data_get_cancelable(&ViewDataGetCancelable {
        session_id,
        view_short_name: "VW_CRIT_USER",
        class_id: "USER",
        rows_limit: Some(5),
        ..Default::default()
      })
      .await
  };
  let disconnect = client.session_deinit(session_id).await;
  let rows = rows?;
  disconnect?;

  // Печатаем данные в консоль
  for row in rows {
    for item in row.row_item {
      println!("{} = {}", item.column_name, item.value);
    }
    println!("---");
  }

  Ok(())
}
