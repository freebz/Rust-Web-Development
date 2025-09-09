// 코드 8-9 routes/question.rs 경로 핸들러에서 .map_err 사용하기

...
pub async fn add_question(
    store: Store,
    new_question: NewQuestion,
) -> Result<impl warp::Reply, warp::Rejection> {
    let client = reqwest::Client::new();
    let res = client
        .post("https://api.apilayer.com/bad_words?censor_character=*")
        .header("apikey", "XXXXX")
        .send()
        .await
        .map_err(|e| handle_errors::Error::ExternalAPIError(e))?
        .text()
        .await
        .map_err(|e| handle_errors::Error::ExternalAPIError(e))?;
    println!("{}", res);
    
    match store.add_question(new_question).await {
        Ok(_) => Ok(warp::reply::with_status(
            "Question added",
            StatusCode::OK
        )),
        Err(e) => Err(warp::reject::custom(e))
    }
}