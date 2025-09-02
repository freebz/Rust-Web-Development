// 코드 3-19 CORS가 허용되지 않을 때 의미 있는 에러를 추가하기

use warp::{Filter, reject::Reject, Rejection, Reply, http::StatusCode, http::Method,
filters::{
    cors::CorsForbidden,
}};

...

async fn return_error(r: Rejection) -> Result<impl Reply, Rejection> {
    if let Some(error) = r.find::<CorsForbidden>() {
        Ok(warp::reply::with_status(
            error.to_string(),
            StatusCode::FORBIDDEN,
        ))
    } else if let Some(InvalidId) = r.find::<InvalidId>() {
        Ok(warp::reply::with_status(
            "No valid IO presented".to_string(),
            StatusCode::UNPROCESSABLE_ENTITY,
        ))
    } else {
        Ok(warp::reply::with_status(
            "Route not found".to_string(),
            StatusCode::NOT_FOUND,
        ))
    }
}
...