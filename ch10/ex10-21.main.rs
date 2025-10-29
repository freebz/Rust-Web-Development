// 코드 10-21 config 변수의 초기화로 수정된 main.rs

#![warn(clippy::all)]

use handle_errors::return_error;
use std::env;
use tracing_subscriber::fmt::format::FmtSpan;
use warp::{http::Method, Filter};

mod config;
mod routes;
mod store;
mod profanity;
mod types;


#[tokio::main]
async fn main() -> Result<(), handle_errors::Error> {
    let config = config::Config::new().expect("Config can't be set");

    let log_filter = format!(
        "handle_errors={},rust_web_dev={},warp={}",
        config.log_level, config.log_level, config.log_level
    );

    let store = store::Store::new(&format!(
        "postgres://{}:{}@{}:{}/{}",
        config.db_user,
        config.db_password,
        config.db_host,
        config.db_port,
        config.db_name
    ))
    .await
    .map_err(|e| handle_errors::Error::DatabaseQueryError(e))?;


    ...
    
    warp::serve(routes).run(([127, 0, 0, 1], config.port)).await;

    Ok(())
}
