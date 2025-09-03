// 코드 4-3 저장소에 생성자 추가하기

use std::collections::HashMap;
...
impl Store {
    fn new() -> Self {
        Store {
            questions: HashMap::new(),
        }
    }
}
...