// 코드 7-18 routes/question.rs의 add_question 경로 핸들러 수정

use crate::types::question::{Question, QuestionId, NewQuestion};
...
pub async fn add_question(
    store: Store,
    new_question: NewQuestion,
) -> Result<impl warp::Reply, warp::Rejection> {
    if let Err(e) = store.add_question(new_question).await {
        return Err(warp::reject::custom(Error::DatabaseQueryError(e)));
    }
    
    Ok(warp::reply::with_status("Question added", StatusCode::OK))
}
...