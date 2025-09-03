// 코드 4-31 저장소에 질문을 추가하는 경로 핸들러 추가하기

...
async fn add_question(
    store: Store,
    question: Question,
) -> Result<impl warp::Reply, warp::Rejection> {
    store.questions.write().await.insert(question.id.clone(), question);

    Ok(warp::reply::with_status(
        "Question added",
        StatusCode::OK,
    ))
}
...