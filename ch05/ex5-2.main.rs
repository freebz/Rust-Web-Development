// 코드 5-2 main.rs의 Reject 트레이트 Warp를 error 모듈로 옮기기

use warp::{
    filters::{body::BodyDeserializeError, cors::CorsForbidden},
    http::Method,
    http::StatusCode,
    // reject::Reject,
    Filter, Rejection, Reply,
};

mod error {
    use warp::reject::Reject;
    #[derive(Debug)]
    enum Error {
        ParseError(std::num::ParseIntError),
        MissingParameters,
        QuestionNotFound,
    }
    ...
}
...