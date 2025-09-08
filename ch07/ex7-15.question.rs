// 코드 7-15 routes/question.rs에서 수정한 get_questions 경로 핸들러

...
use crate::types::pagination::{extract_pagination, Pagination};
use tracing::{event, info, instrument, Level};

#[instrument]
pub async fn get_questions(
    params: HashMap<String, String>,
    store: Store,
) -> Result<impl warp::Reply, warp::Rejection> {
    // info!("querying questions");
    event!(target: "practical_rust_book", Level::INFO, "querying questions");
    let mut pagination = Pagination::default();

    if !params.is_empty() {
        event!(Level::INFO, pagination = true);
        let pagination = extract_pagination(params)?;
    //     let res: Vec<Question> =
    //         store.questions.read().await.values().cloned().collect();
    //     let res = &res[pagination.start..pagination.end];
    //     Ok(warp::reply::json(&res))
    // } else {
    //     let res: Vec<Question> =
    //         store.questions.read().await.values().cloned().collect();
    //     Ok(warp::reply::json(&res))
    }
    info!(pagination = false);
    let res: Vec<Question> = match store
        .get_questions(pagination.limit, pagination.offset)
        .await
    {
        Ok(res) => res,
        Err(e) => {
            return Err(warp::reject::custom(Error::DatabaseQueryError(e)));
        }
    };

    Ok(warp::reply::json(&res))
}
...