// 코드 6-27 src/store.rs의 Store 구조체에 Debug 트레이트 추가하기

...
#[derive(Debug, Clone)]
pub struct Store {
    pub questions: Arc<RwLock<HashMap<QuestionId, Question>>>,
    pub answers: Arc<RwLock<HashMap<AnswerId, Answer>>>,
}
...