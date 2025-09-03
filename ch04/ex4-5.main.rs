// 코드 4-5 derive 매크로에 비교 트레이트 구현하기

#[derive(Serialize, Debug, Clone, Eq, Hash)]
struct QuestionId(String);
...