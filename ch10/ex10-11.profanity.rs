// 코드 10-11 check_profanity 함수에서 .env 파일의 API 키 사용하기

use std::env;
...
pub async fn check_profanity(content: String) -> Result<String, handle_errors::Error> {
    // ENV VARIABLE이 설정되었는지 main.rs에서 이미 확인했다
    // 그러니 여기에서는 unwrap()을 해도 안전하다
    let api_key = env::var("BAD_WORDS_API_KEY").unwrap();

    let retry_policy = ExponentialBackoff::builder().build_with_max_retries(3);
    
    let client = ClientBuilder::new(reqwest::Client::new())
        .with(RetryTransientMiddleware::new_with_policy(retry_policy))
        .build();
    
    let res = client
        .post("https://api.apilayer.com/bad_words?censor_character=*")
        .header("apikey", api_key)
        .body(content)
        .send()
        .await
        .map_err(|e| handle_errors::Error::MiddlewareReqwestAPIError(e))?;
    ...
    }
}