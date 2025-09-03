// 코드 5-6 다른 모듈에서 접근할 수 있도록 return_error 함수 공개하기

...
mod error {
    ...
    pub async fn return_error(r: Rejection) -> Result<impl Reply, Rejection> {
        if let Some(error) = r.find::<Error>() {
            Ok(warp::reply::with_status(
                error.to_string(),
                StatusCode::RANGE_NOT_SATISFIABLE,
            ))
        ...
        }
    }
}

...

#[tokio::main]
async fn main() {
    let store = Store::new();
    let store_filter = warp::any().map(move || store.clone());
    ...
    let routes = get_questions
        .or(add_question)
        .or(add_answer)
        .or(update_question)
        .or(delete_question)
        .with(cors)
        .recover(error::return_error);
    
    warp::serve(routes)
        .run(([127, 0, 0, 1], 3030))
        .await;
}
