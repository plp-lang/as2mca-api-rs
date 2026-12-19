//! `cargo run --example view` — первые пять строк `::[USER].[VW_CRIT_USER]`.
//! `cargo run --example view -- <class_id> <view_short_name> <sum_column> <group_column>` — суммы по группам.
//! `cargo run --example view -- stats <class_id> <view_short_name> <column_name>` — статистика по колонке.

use std::time::Duration;

use as2mca_api::client::Client;
use as2mca_api::requests::{
  GroupColumn, GroupColumns, SumColumn, SumColumns, ViewDataGet, ViewDataStatisticsOnColumnGetCancelable,
  ViewDataSumColumnsGet,
};
use as2mca_api::responses::{Session, StatisticsOnColumnCancelable};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<_> = std::env::args().skip(1).collect();
  if !matches!(args.len(), 0 | 4) {
    return Err(
      concat!(
        "Использование: view [<class_id> <view_short_name> <sum_column> <group_column>]\n",
        "              view stats <class_id> <view_short_name> <column_name>"
      )
      .into(),
    );
  }

  let api_url = std::env::var("AS2MCA_API_URL").unwrap_or_else(|_| "http://localhost:3000/platform2mca/".to_string());
  let username = std::env::var("AS2MCA_API_USERNAME").unwrap_or_else(|_| "test".to_string());
  let password = std::env::var("AS2MCA_API_PASSWORD").unwrap_or_else(|_| "test".to_string());

  // Создаём клиент
  let client = Client::new(api_url)?;

  // Basic‑аутентификация и активация сессии
  client.authbasic(&username, &password).await?;
  let Session { ref session_id, .. } = client.session_init(None).await?;

  if let [mode, class_id, view_short_name, column_name] = args.as_slice()
    && mode == "stats"
  {
    let statistics = tokio::time::timeout(
      Duration::from_secs(30),
      column_statistics(&client, session_id, class_id, view_short_name, column_name),
    )
    .await;
    let disconnect = client.session_deinit(session_id).await;
    let statistics = statistics??;
    disconnect?;
    for (name, value) in [
      ("Average", statistics.average),
      ("Minimum", statistics.minimum),
      ("Maximum", statistics.maximum),
      ("Sum", statistics.sum),
      ("Count", statistics.count),
    ] {
      if let Some(value) = value {
        println!("{name} = {value}");
      }
    }
    return Ok(());
  }

  let rows = if let [class_id, view_short_name, sum_column, group_column] = args.as_slice() {
    client
      .view_data_sum_columns_get(&ViewDataSumColumnsGet {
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
      .view_data_get(&ViewDataGet {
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

async fn column_statistics(
  client: &Client,
  session_id: &str,
  class_id: &str,
  view_short_name: &str,
  column_name: &str,
) -> as2mca_api::error::Result<StatisticsOnColumnCancelable> {
  let mut statistics = client
    .view_data_statistics_on_column_get_cancelable(&ViewDataStatisticsOnColumnGetCancelable {
      session_id: Some(session_id),
      class_id: Some(class_id),
      view_short_name: Some(view_short_name),
      column_name: Some(column_name),
      ..Default::default()
    })
    .await?;
  while let Some(job) = statistics.job
    && [
      &statistics.average,
      &statistics.minimum,
      &statistics.maximum,
      &statistics.sum,
      &statistics.count,
    ]
    .into_iter()
    .all(Option::is_none)
  {
    let wait = statistics
      .next_ping_timeout
      .and_then(|millis| u64::try_from(millis).ok())
      .unwrap_or(1000);
    tokio::time::sleep(Duration::from_millis(wait)).await;
    statistics = client.view_data_statistics_on_column_job_ping(session_id, job).await?;
  }
  Ok(statistics)
}
