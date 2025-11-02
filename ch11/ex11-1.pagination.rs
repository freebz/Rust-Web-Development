// 코드 11-1 src/types/pagination.rs 내부에 있는 extract_pagination 함수

...
pub fn extract_pagination(params: HashMap<String, String>) ->
    Result<Pagination, Error>
{
    // 나중에 더 개선할 수 있다
    if params.contains_key("limit") && params.contains_key("offset") {
        return Ok(Pagination {
            // limit 매개변수를 쿼리에서 가져와
            // 숫자로 변환을 시도한다
            limit: Some(
                params
                    .get("limit")
                    .unwrap()
                    .parse::<u32>()
                    .map_err(Error::ParseError)?
            ),
            // offset 매개변수를 쿼리에서 가져와
            // 숫자로 변환을 시도한다
            offset: params
                .get("offset")
                .unwrap()
                .parse::<u32>()
                .map_err(Error::ParseError)?,
        });
    }

    Err(Error::MissingParameters)
}