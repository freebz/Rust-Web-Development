// 코드 4-4 질문을 추가하는 메서드를 저장소에 추가하기

...
impl Store {
    ...

    fn add_question(mut self, question: Question) -> Self {
        self.questions.insert(question.id.clone(), question);
        self
    }
}
...