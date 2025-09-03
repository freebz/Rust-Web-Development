// 코드 4-29 스레드에 안전한 HashMap 만들기

...
use std::sync::Arc;
use tokio::sync::RwLock;
...
#[derive(Clone)]
struct Store {
    questions: Arc<RwLock<HashMap<QuestionId, Question>>>,
}
impl Store {
    fn new() -> Self {
        Store {
            questions: Arc::new(RwLock::new(Self::init())),
        }
    }
    ...
}
...