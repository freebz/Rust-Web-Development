// 코드 8-10 제대로 API 에러를 처리하도록 확장된 에러 처리를 사용하기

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
        .map_err(|e| handle_errors::Error::ExternalAPIError(e))?;

    match res.error_for_status() {
        Ok(res) => {
            let res = res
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

        Err(err) => Err(warp::reject::custom(
            handle_errors::Error::ExternalAPIError(err),
        )),
    }
}