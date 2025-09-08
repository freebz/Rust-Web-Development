// 코드 7-8 store.rs를 수정해 JSON 파일을 데이터베이스 연결로 바꾸기

// use std::collections::HashMap;
// use std::sync::Arc;
// use tokio::sync::RwLock;
use sqlx::postgres::{PgPool, PgPoolOptions, PgRow};
use sqlx::Row;

use crate::types::{
    answer::{Answer, AnswerId},
    question::{Question, QuestionId},
};

#[derive(Debug, Clone)]
pub struct Store {
    pub connection: PgPool,
}

impl Store {
    pub async fn new(db_url: &str) -> Self {
        let db_pool = match PgPoolOptions::new()
            .max_connections(5)
            .connect(db_url)
            .await
        {
            Ok(pool) => pool,
            Err(e) => panic!("DB 연결을 하지 못했습니다: {}", e),
        };

        Store {
            connection: db_pool,
        }
    }

    // fn init() -> HashMap<QuestionId, Question> {
    //     let file = include_str!("../questions.json");
    //     serde_json::from_str(file).expect("can't read questions.json")
    // }
}
...