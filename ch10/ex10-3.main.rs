// 코드 10-3 main.rs 안의 setup.toml 파일에서 매개변수 읽기

#![warn(clippy::all)]

use config::Config;
use handle_errors::return_error;
use tracing_subscriber::fmt::format::FmtSpan;
use warp::{http::Method, Filter};

mod routes;
mod store;
mod profanity;
mod types;

#[derive(Debug, Default, serde::Deserialize, PartialEq)]
struct Args {
    log_level: String,
    /// Postgres 데이터베이스 URL
    database_host: String,
    /// 데이터베이스 연결 포트 번호
    database_port: u16,
    /// 데이터페이스 이름
    database_name: String,
    /// 웹 서버 포트 번호
    port: u16,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let config = Config::builder()
        .add_source(config::File::with_name("setup"))
        .build()
        .unwrap();
    
    let config = config
        .try_deserialize::<Args>()
        .unwrap();
    
    let log_filter = std::env::var("RUST_LOG").unwrap_or_else(|_| {
        format!(
            "handle_errors={},rust_web_dev={},warp={}",
            config.log_level, config.log_level, config.log_level
        )
    });

    let store = store::Store::new(&format!(
        "postgres://{}:{}/{}",
        config.database_host, config.database_port, config.database_name
    ))
    .await;

    ...
    
    warp::serve(routes).run(([127, 0, 0, 1], config.port)).await;

    Ok(())
}
