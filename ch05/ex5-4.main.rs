// 코드 5-4 Error 열거 타입에 pub 키워드를 추가해 다른 모듈에서 접근할 수 있도록 한다

...
mod error {
    use warp::reject::Reject;

    #[derive(Debug)]
    pub enum Error {
        ParseError(std::num::ParseIntError),
        MissingParameters,
        QuestionNotFound,
    }
    ...
}