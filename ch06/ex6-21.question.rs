// 코드 6-21 get_questions 경로 핸들러에 로그를 붙이기

...
pub async fn get_questions(
    params: HashMap<String, String>,
    store: Store,
) -> Result<impl warp::Reply, warp::Rejection> {
    log::info!("Start querying questions");
    if !params.is_empty() {
        let pagination = extract_pagination(params)?;
        log::info!("Pagination set {:?}", &pagination);
        let res: Vec<Question> =
            store.questions.read().await.values().cloned().collect();
        let res = &res[pagination.start..pagination.end];
        Ok(warp::reply::json(&res))
    } else {
        log::info!("No pagination used");
        let res: Vec<Question> =
            store.questions.read().await.values().cloned().collect();
        Ok(warp::reply::json(&res))
    }
}
...