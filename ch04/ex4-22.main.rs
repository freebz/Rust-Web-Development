// 코드 4-22 사용자 정의 Error 열거 타입 추가하기

...
#[derive(Debug)]
enum Error {
    ParseError(std::num::ParseIntError),
    MissingParameters,
}
...