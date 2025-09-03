// 코드 5-21 src/types/pagination.rs 문서화하기

...
/// Pagination 구조체는 쿼리 매개변수에서 추출된다
#[derive(Debug)]
pub struct Pagination {
    /// 반환할 첫 번째 아이템의 인덱스
    pub start: usize,
    /// 반환될 마지막 아이템의 인덱스
    pub end: usize,
}

/// 매개변수를 /questions 경로에서 추출하기
/// # 예제 쿼리
/// 이 경로에 대한 GET 요청에는 반환 받기 원하는 질문만 반환 받도록
/// 페이지 정보가 추가될 수 있다
/// /questions?start=1&end=10
pub fn extract_pagination(
    params: HashMap<String, String>
) -> Result<Pagination, Error> {
    // 나중에 더 개선할 수 있다
    if params.contains_key("start") && params.contains_key("end") {
        return Ok(Pagination {
        // start 매개변수를 쿼리에서 가져와
        // 숫자로 변환을 시도한다
            start: params
                .get("start")
                .unwrap()
                .parse::<usize>()
                .map_err(Error::ParseError)?,
        // end 매개변수를 쿼리에서 가져와
        // 숫자로 변환을 시도한다
            end: params
                .get("end")
                .unwrap()
                .parse::<usize>()
                .map_err(Error::ParseError)?,
        });
    }

    Err(Error::MissingParameters)
}