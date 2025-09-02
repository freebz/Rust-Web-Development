// 코드 3-5 Warp의 json 함수 서명

pub fn json<T>(val: &T) -> Json 
where
    T: Serialize, 
...