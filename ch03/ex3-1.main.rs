// 코드 3-1 경로 필터 객체를 붙여 Warp 시작하기

...
// warp에서 Filter 트레이트를 가져온다
use warp::Filter;
...
#[tokio::main]
async fn main() {
    // 경로 필터를 만든다
    let hello = warp::path("hello").map(|| format!("Hello, World!"));

    // 서버를 시작하고 경로 필터를 서버에 전달한다
    warp::serve(hello).run(([127, 0, 0, 1], 3030)).await;
}
