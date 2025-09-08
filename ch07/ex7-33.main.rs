// 코드 7-33 PostgreSQL을 SQLite로 바꾸기 위해 main.rs의 SQL URL 수정하기

#[tokio::main]
async fn main() {
    let log_filter = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "handle_errors=warn,practical_rust_book=info,warp=error".to_owned());
    
    let store = store::Store::new("sqlite:rustwebdev.db").await;

    sqlx::migrate!()
        .run(&store.clone().connection)
        .await
        .expect("Cannot run migration");
    ...
}
