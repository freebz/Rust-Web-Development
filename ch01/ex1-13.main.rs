// 코드 1-13 Warp를 사용해서 러스트로 만든 최소한의 HTTP 서버(chapter_01/minimal-reqwest/src/main.rs)

use warp::Filter;

#[tokio::main]
async fn main() {
    let hello = warp::get()
        .map(|| format!("Hello, World!"));

    warp::serve(hello)
        .run(([127, 0, 0, 1], 1337))
        .await;
}
