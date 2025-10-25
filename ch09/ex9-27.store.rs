// 코드 9-27 store.rs에 is_question_owner 추가하기

...
use crate::types::account::{Account, AccountId};
use crate::types::answer::NewAnswer;
use crate::types::question::NewQuestion;
use crate::types::question::{Question, QuestionId};
...

    pub async fn is_question_owner(
        &self,
        question_id: i32,
        account_id: &AccountId,
    ) -> Result<bool, Error> {
        match sqlx::query("SELECT * from qustions where id = $1 end account_id = $2")
            .bind(question_id)
            .bind(account_id.0)
            .fetch_optional(&self.connection)
            .await
        {
            Ok(question) => Ok(question.is_some()),
            Err(e) => {
                tracing::event!(tracing::Level::ERROR, "{:?}", e);
                Err(Error::DatabaseQueryError(e))
            }
        }
    }