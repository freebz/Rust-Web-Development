// 코드 8-5 routes/question.rs에서 HTTP 호출 추가

pub async fn add_question(
    store: Store,
    new_question: NewQuestion,
) -> Result<impl warp::Reply, warp::Rejection> {
    let client = reqwest::Client::new();
    let res = client
        .post("https://api.apilayer.com/bad_words?censor_character=*")
        .header("apikey", "********") // 이 부분에는 위에서 얻은 API 키를 사용한다.
        .send()
        .await?
        .text()
        .await?;
    println!("{}", res);
    
    match store.add_question(new_question).await {
        Ok(_) => Ok(warp::reply::with_status(
            "Question added",
            StatusCode::OK
        )),
        Err(e) => Err(warp::reject::custom(e))
    }
}