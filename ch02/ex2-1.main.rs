// 코드 2-1 Question 타입의 생성과 구현

struct Question {
    id: QuestionId,
    title: String,
    content: String,
    tags: Option<Vec<String>>,
}
struct QuestionId(String);

impl Question {
    fn new(
        id: QuestionId,
        title: String,
        content: String,
        tags: Option<Vec<String>>)
    -> Self {
        Question {
            id,
            title,
            content,
            tags,
        }
    }
}