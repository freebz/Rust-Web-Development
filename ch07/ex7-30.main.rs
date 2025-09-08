// 코드 7-30 코드베이스에서 마이그레이션 실행하기

#[tokio::main]
async fn main() {
    let log_filter = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "handle_errors=warn,practical_rust_book=info,warp=error".to_owned());

    let store = store::Store::new("postgres://localhost:5432/rustwebdev").await;

    sqlx::migrate!()
        .run(&store.clone().connection)
        .await
        .expect("Cannot run migration");

    let store_filter = warp::any().map(move || store.clone());
...
}
