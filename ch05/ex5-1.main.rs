// 코드 5-1 main.rs 내에서 에러 처리를 그룹화한 error 모듈

...
mod error {
    #[derive(Debug)]
    enum Error {
        ParseError(std::num::ParseIntError),
        MissingParameters,
        QuestionNotFound,
    }
    
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            match *self {
                Error::ParseError(ref err) => {
                    write!(f, "Cannot parse parameter: {}", err)
                }
                Error::MissingParameters => write!(f, "Missing parameter"),
                Error::QuestionNotFound => write!(f, "Question not found"),
            }
        }
    }
    
    impl Reject for Error {}
}
...