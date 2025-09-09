# 코드 8-12 API 키가 잘못 설정되었다는 내부 에러 메시지

cargo run
#    Compiling handle-errors v0.1.0 (/private/tmp/pratical-rust-book/handle-errors)
#    Compiling practical-rust-book v0.1.0 (/private/tmp/pratical-rust-book)
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.39s
#      Running `target/debug/practical-rust-book`
# 2025-09-08T08:07:27.929479Z  INFO get_questions request{method=POST path=/questions id=a7b0c24e-503b-4e8d-b5fe-4398fc4990d0}: practical_rust_book: close time.busy=37.3µs time.idle=64.8µs
# 2025-09-08T08:07:28.756289Z ERROR warp::filters::trace: unable to process request (internal error) status=500 error=Some(Rejection([MethodNotAllowed, MethodNotAllowed, ExternalAPIError(reqwest::Error { kind: Status(401), url: Url { scheme: "https", cannot_be_a_base: false, username: "", password: None, host: Some(Domain("api.apilayer.com")), port: None, path: "/bad_words", query: Some("censor_character=*"), fragment: None } }), MethodNotAllowed]))
# 2025-09-08T08:07:28.756406Z ERROR handle_errors: HTTP status client error (401 Unauthorized) for url (https://api.apilayer.com/bad_words?censor_character=*)