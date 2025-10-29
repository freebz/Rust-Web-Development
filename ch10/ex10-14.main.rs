// 코드 10-14 애플리케이션 버전을 tracing info에 추가하기

...
#[tokio::main]
async fn main() -> Result<(), handle_errors::Error> {
    ...
    
    tracing::info!("Q&A service build ID {}", env!("RUST_WEB_DEV_VERSION"));
    
    warp::serve(routes).run(([127, 0, 0, 1], port)).await;

    Ok(())
}
