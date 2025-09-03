// 코드 4-6 QuestionId 구조체에 PartialEq 트레이트 추가하기

#[derive(Serialize, Debug, Clone, Eq, Hash, PartialEq)]
struct QuestionId(String);
...