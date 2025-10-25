// 코드 9-9 Store 객체에 add_account 함수 추가하기

...
use crate::types::{
    account::Account,
    answer::{Answer, AnswerId, NewAnswer},
    question::{Question, QuestionId, NewQuestion},
};
...
    pub async fn add_account(&self, account: Account) -> Result<bool, Error> {
        match sqlx::query("INSERT INTO accounts (email, password) VALUES ($1, $2)")
            .bind(account.email)
            .bind(account.password)
            .execute(&self.connection)
            .await
        {
            Ok(_) => Ok(true),
            Err(error) => {
                tracing::event!(
                    tracing::Level::ERROR,
                    code = error
                        .as_database_error()
                        .unwrap()
                        .code()
                        .unwrap()
                        .parse::<i32>()
                        .unwrap(),
                    db_message = error
                        .as_database_error()
                        .unwrap()
                        .message(),
                    constraint = error
                        .as_database_error()
                        .unwrap()
                        .constraint()
                        .unwrap()
                );
                Err(Error::DatabaseQueryError)
            }
        }
    }
...