// 코드 2-21 Warp를 이용한 최소한의 러스트 웹 서버

use warp::Filter;

#[tokio::main]
async fn main() {
    let hello = warp::get()
        .map(|| format!("Hello, World!"));

    warp::serve(hello)
        .run(([127, 0, 0, 1], 1337)).await;
}