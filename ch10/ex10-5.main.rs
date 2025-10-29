// 코드 10-5 main.rs에서 명령줄 인수를 clap으로 파싱하기

#![warn(clippy::all)]

use clap::Parser;
...
/// Q&A 웹 서비스 API
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    /// 로깅할 에러 수준(info, warn, error)
    #[clap(short, long, default_value = "warn")]
    log_level: String,
    /// Postgres 데이터베이스 URL
    #[clap(long, default_value = "localhost")]
    database_host: String,
    /// 데이터베이스 연결 포트 번호
    #[clap(long, default_value = "5432")]
    database_port: u16,
    /// 데이터페이스 이름
    #[clap(long, default_value = "rustwebdev")]
    database_name: String,
    /// 웹 서버 포트 번호
    #[clap(long, default_value = "8080")]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let args = Args::parse();
    
    let log_filter = std::env::var("RUST_LOG").unwrap_or_else(|_| {
        format!(
            "handle_errors={},rust_web_dev={},warp={}",
            args.log_level, args.log_level, args.log_level
        )
    });

    let store = store::Store::new(&format!(
        "postgres://{}:{}/{}",
        args.database_host, args.database_port, args.database_name
    ))
    .await;

    sqlx::migrate!()
        .run(&store.clone().connection)
        .await?;

    let store_filter = warp::any().map(move || store.clone());

    ...
    warp::serve(routes).run(([127, 0, 0, 1], args.port)).await;

    Ok(())
}
