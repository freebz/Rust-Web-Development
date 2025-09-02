// 코드 3-2 main 함수의 현재 상태

...
#[tokio::main]
async fn main() {
    let hello = warp::path("hello")
        .map(|| format!("Hello, World!")); 
    warp::serve(hello)
        .run(([127, 0, 0, 1], 3030))
        .await;
}
