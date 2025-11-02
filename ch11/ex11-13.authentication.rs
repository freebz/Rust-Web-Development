// 코드 11-13 src/routes/authentication.rs의 auth 필터 테스트하기

...
#[cfg(test)]
mod authentication_tests {
    use super::{auth, env, issue_token, AccountId};

    #[tokio::test]
    async fn post_questions_auth() {
        env::set_var("PASETO_KEY", "RANDOM WORDS WINTER MACINTOSH PC");
        let token = issue_token(AccountId(3));

        let filter = auth();

        let res = warp::test::request()
            .header("Authorization", token)
            .filter(&filter);
        
        assert_eq!(res.await.unwrap().account_id, AccountId(3));
    }
}