// 코드 7-20 routes/question.rs 내의 update_question

pub async fn update_question(
    id: i32,
    store: Store,
    question: Question,
) -> Result<impl warp::Reply, warp::Rejection> {
    let res = match store.update_question(question, id).await {
        Ok(res) => res,
        Err(e) => {
            return Err(warp::reject::custom(Error::DatabaseQueryError(e)));
        }
    };
    
    Ok(warp::reply::json(&res))
}