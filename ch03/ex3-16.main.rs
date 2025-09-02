// 코드 3-16 CORS가 실패할 때 받는 에러 타입을 디버깅하기

...
async fn return_error(r: Rejection) -> Result<impl Reply, Rejection> {
    println!("{:?}", r);
    if let Some(InvalidId) = r.find::<InvalidId>() {
        Ok(warp::reply::with_status(
            "No valid IO presented",
            StatusCode::UNPROCESSABLE_ENTITY,
        ))
    } else {
        Ok(warp::reply::with_status(
            "Route not found",
            StatusCode::NOT_FOUND,
        ))
    }
    ...
}
...
#[tokio::main]
async fn main() {
    let cors = warp::cors()
        .allow_any_origin()
        .allow_header("not-in-the-request")
        .allow_methods(
            &[Method::PUT, Method::DELETE, Method::GET, Method::POST]
        );
    ...
    let get_items = warp::get()
        .and(warp::path("questions"))
        .and(warp::path::end())
        .and_then(get_questions);
    
    let routes = get_items.with(cors).recover(return_error);
}
