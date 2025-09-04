# 코드 6-16 사용자 정의 로그 필터를 경로 객체에 추가하면 얻어지는 로그

cargo run
   Compiling practical-rust-book v0.1.0 (/private/tmp/warp_server)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.11s
     Running `target/debug/practical-rust-book`
2025-09-04T09:52:34.498791+09:00 ERROR practical_rust_book - This is an error
2025-09-04T09:52:34.499146+09:00 INFO practical_rust_book - This is info!
2025-09-04T09:52:34.499178+09:00 WARN practical_rust_book - This is a warning!
2025-09-04T09:52:34.500007+09:00 INFO warp::server - Server::run; addr=127.0.0.1:3030
2025-09-04T09:52:34.500034+09:00 INFO warp::server - listening on http://127.0.0.1:3030
GET /questions 200 OK