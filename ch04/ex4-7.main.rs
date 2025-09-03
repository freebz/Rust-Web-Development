// 코드 4-7 init 메서드를 Store에 추가하고 예제 질문 추가하기

...
impl Store {
    ...
    fn init(self) -> Self {
        let question = Question::new(
            QuestionId::from_str("1").expect("Id not set"),
            "How?".to_string(),
            "Please help!".to_string(),
            Some(vec!["general".to_string()]),
        );
        self.add_question(question)
    }
    
    fn add_question(mut self, question: Question) -> Self {
        ...
    }
}
...