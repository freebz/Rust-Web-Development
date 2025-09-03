// 코드 4-17 구조를 알아보기 위해 매개변수 디버깅하기

...
async fn get_questions(
    params: HashMap<String, String>,
    store: Store
) -> Result<impl Reply, Rejection> {
    println!("{:?}", params);
    let res: Vec<Question> = store.questions.values().cloned().collect();
    
    Ok(warp::reply::json(&res))
}
...