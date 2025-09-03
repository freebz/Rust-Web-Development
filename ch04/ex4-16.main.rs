// 코드 4-16 쿼리 매개변수 HashMap을 경로 핸들러에 추가하기

...
async fn get_questions(
    params: HashMap<String, String>,
    store: Store
) -> Result<impl Reply, Rejection> {
    let res: Vec<Question> = store.questions.values().cloned().collect();
    Ok(warp::reply::json(&res))
}
...