// 코드 5-3 네임스페이스를 추가하여 Error 열거 타입을 새로운 error 모듈에서 임포트하기

fn extract_pagination(
    params: HashMap<String, String>
) -> Result<Pagination, error::Error> {
    ...
    Err(error::Error::MissingParameters)
}