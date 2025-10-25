// 코드 9-20 src/routes/authentication.rs에서 토큰에 타임스탬프 추가하기

use chrono::prelude::*;
use argon2::{self, Config};
// use paseto::v2::local_paseto;
...
fn issue_token(account_id: AccountId) -> String {
    let current_date_time = Utc::now();
    let dt = current_date_time + chrono::Duration::days(1);

    paseto::tokens::PasetoBuilder::new()
        .set_encryption_key(&Vec::from("RANDOM WORDS WINTER MACINTOSH PC".as_bytes()))
        .set_expiration(&dt)
        .set_not_before(&Utc::now())
        .set_claim("account_id", serde_json::json!(account_id))
        .build()
        .expect("Failed to current paseto token w/ builder")
}