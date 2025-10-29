// 코드 10-18 main.rs에 .env 변수 관련 내역과 서버 IP 주소 관련 수정하기

...
/// Q&A 웹 서비스 API
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    /// 로깅할 에러 수준(info, warn, error)
    #[clap(short, long, default_value = "warn")]
    log_level: String,
    /// 서버가 대기할 포트
    #[clap(short, long, default_value = "8080")]
    port: u16,
    /// 데이터베이스 사용자
    #[clap(long, default_value = "user")]
    db_user: String,
    /// Postgres 데이터베이스 URL
    #[clap(long, default_value = "localhost")]
    database_host: String,
    /// 데이터베이스 연결 포트 번호
    #[clap(long, default_value = "5432")]
    database_port: u16,
    /// 데이터페이스 이름
    #[clap(long, default_value = "rustwebdev")]
    database_name: String,
}

#[tokio::main]
async fn main() -> Result<(), handle_errors::Error> {
    ...
    let db_user = env::var("POSTGRES_USER").
        unwrap_or(args.db_user.to_owned());
    let db_password = env::var("POSTGRES_PASSWORD").unwrap();
    let db_host = env::var("POSTGRES_HOST").
        unwrap_or(args.db_host.to_owned());
    let db_port = env::var("POSTGRES_PORT").unwrap_or(args.db_port.to_string());
    let db_name = env::var("POSTGRES_DB").
        unwrap_or(args.db_name.to_owned());
    
    let log_filter = std::env::var("RUST_LOG").unwrap_or_else(|_| {
        format!(
            "handle_errors={},rust_web_dev={},warp={}",
            args.log_level, args.log_level, args.log_level
        )
    });

    let store = store::Store::new(&format!(
        "postgres://{}:{}@{}:{}/{}",
        db_user, db_password, db_host, db_port, db_name
    ))
    .await
    .map_err(|e| handle_errors::Error::DatabaseQueryError(e))?;
    ...
    
    warp::serve(routes).run(([127, 0, 0, 1], port)).await;

    Ok(())
}
