// 코드 7-16 NewQustion을 /types/question.rs에 추가하기

...
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct NewQuestion {
    pub title: String,
    pub content: String,
    pub tags: Option<Vec<String>>,
}