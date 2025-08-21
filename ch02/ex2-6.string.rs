// 코드 2-6 표준 라이브러리의 String 정의(https://doc.rust-lang.org/src/alloc/string.rs.html#365-367)

pub struct String {
    vec: Vec<u8>,
}