// 코드 3-13 정확한 CORS 헤더를 반환할 수 있도록 애플리케이션 준비하기

use warp::{Filter, reject::Reject, Rejection, Reply, http::StatusCode, http::Method};
...
#[tokio::main]
async fn main() {
    let cors = warp::cors()
        .allow_any_origin()
        .allow_header("content-type")
        .allow_methods(&[Method::PUT, Method::DELETE, Method::GET, Method::POST]);
        
    let get_items = warp::get()
        .and(warp::path("questions"))
        .and(warp::path::end())
        .and_then(get_questions);
    
    let routes = get_items.with(cors).recover(return_error);
    
    warp::serve(routes)
        .run(([127, 0, 0, 1], 3030))
        .await;
}