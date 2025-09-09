// 코드 8-15 수정된 routes/question.rs 파일과 경로 핸들러

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct APIResponse {
    message: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
struct BadWord {
    original: String,
    word: String,
    deviations: i64,
    info: i64,
    #[serde(rename = "replacedLen")]
    replaced_len: i64,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
struct BadWordsResponse {
    content: String,
    bad_words_total: i64,
    bad_words_list: Vec<BadWord>,
    censored_content: String,
}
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
        .map_err(|e| handle_errors::Error::ExternalAPIError(e))?;

    if !res.status().is_success() {
        if res.status().is_client_error() {
            let err = transform_error(res).await;
            return Err(warp::reject::custom(handle_errors::Error::ClientError(err)));
        }
    }

    // match res.error_for_status() {
    //     Ok(res) => {
    //         let res = res
    //             .text()
    //             .await
    //             .map_err(|e| handle_errors::Error::ExternalAPIError(e))?;
    //         println!("{}", res);
    //         match store.add_question(new_question).await {
    //             Ok(_) => Ok(warp::reply::with_status(
    //                 "Question added",
    //                 StatusCode::OK
    //             )),
    //             Err(e) => Err(warp::reject::custom(e))
    //         } 
    //     }

    //     Err(err) => Err(warp::reject::custom(
    //         handle_errors::Error::ExternalAPIError(err),
    //     )),
    // }

    let res = res
        .json::<BadWordsResponse>()
        .await
        .map_err(|e| handle_errors::Error::ExternalAPIError(e))?;
    let content = res.censored_content;

    let question = NewQuestion {
        title: new_question.title,
        content,
        tags: new_question.tags,
    };

    match store.add_question(question).await {
        Ok(question) => Ok(warp::reply::json(&question)),
        Err(e) => Err(warp::reject::custom(e)),
    }
}

async fn transform_error(res: reqwest::Response) -> handle_errors::APILayerError {
    handle_errors::APILayerError {
        status: res.status().as_u16(),
        message: res.json::<APIResponse>().await.unwrap().message,
    }
}