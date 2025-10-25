// 코드 9-2 src/types/account.rs 안의 새로운 Account 타입

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Account {
    pub email: String,
    pub password: String,
}