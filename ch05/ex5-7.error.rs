// 코드 5-7 main.rs의 error 모듈을 새로 만든 ㄷrror.rs 파일로 옮기기

mod error {
    use warp::{
        filters::{
            body::BodyDeserializeError,
            cors::CorsForbidden
        },
        reject::Reject,
        Rejection,
        Reply,
        http::StatusCode,
    };

    #[derive(Debug)]
    pub enum Error {
        ParseError(std::num::ParseIntError),
        MissingParameters,
        QuestionNotFound,
    }
    ...
}