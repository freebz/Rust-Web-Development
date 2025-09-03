// 코드 4-2 질문에 대한 로컬 저장소를 만들기

use std::collections::HashMap;
...
struct Store {
    questions: HashMap<QuestionId, Question>,
}
...