// 코드 3-9 경로 필터에서 우리의 에러 필터 사용하기

...

#[tokio::main]
async fn main() {
    let get_items = warp::get()
        .and(warp::path("questions"))
        .and(warp::path::end())
        .and_then(get_questions)
        .recover(return_error);
    
    let routes = get_items;
    
    warp::serve(routes)
        .run(([127, 0, 0, 1], 3030))
        .await;
}

...