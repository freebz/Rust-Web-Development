// 코드 9-15 src/routes/authentication.rs의 login 함수

...
use crate::types::account::{Account, AccountId};
use paseto::v2::local_paseto;
...
pub async fn login(store: Store, login: Account)
-> Result<impl warp::Reply, warp::Rejection> {
    match store.get_account(login.email).await {
        Ok(account) => match verify_password
        (&account.password, login.password.as_bytes()) {
            Ok(verified) => {
                if verified {
                    Ok(warp::reply::json(&issue_token(
                        account.id.expect("id not found"),
                    )))
                } else {
                    Err(warp::reject::custom(handle_errors::Error::WrongPassword))
                }
            }
            Err(e) => Err(warp::reject::custom(
                handle_errors::Error::ArgonLibraryError(e),
            )),
        },
        Err(e) => Err(warp::reject::custom(e)),
    }
}

fn verify_password(hash: &str, password: &[u8]) -> Result<bool, argon2::Error> {
    argon2::verify_encoded(hash, password)
}

fn issue_token(account_id: AccountId) -> String {
    let state = serde_json::to_string(&account_id).expect("Failed to serialize");
    local_paseto(&state, None, "RANDOM WORDS WINTER MACINTOSH PC".as_bytes())
        .expect("Failed to create token")
}