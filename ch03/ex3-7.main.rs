// 코드 3-7 JSON 반환에 Serde의 Serialize 사용하기

use serde::Serialize;

...

#[derive(Debug, Serialize)]
struct Question {
    id: QuestionId(String),
    title: String,
    content: String,
    tags: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
struct QuestionId(String);

...