// 코드 2-20 러스트 표준 라이브러리의 Result 정의

pub enum Result<T, E> {
    Ok(T),
    Err(E),
}