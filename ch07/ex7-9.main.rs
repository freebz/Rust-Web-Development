// 코드 7-9 데이터베이스 URL을 main.rs로 전달하기

...
#[tokio::main]
async fn main() {
    let log_filter = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "practical_rust_book=info,warp=error".to_owned());

    // 사용자 이름과 비밀번호를 넣어야 한다면
    // 연결 문자열은 다음과 같다
    // "postgres://username:password@localhost:5432/rustwebdev"
    let store = store::Store::new("postgres://localhost:5432/rustwebdev").await;
    let store_filter = warp::any().map(move || store.clone());
...
}
