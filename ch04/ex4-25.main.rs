// 코드 4-25 Pagination 구조체를 추가하여 받는 쿼리 매개변수를 구조화한다

...
#[derive(Debug)]
struct Pagination {
    start: usize,
    end: usize,
}
...