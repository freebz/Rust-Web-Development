# 코드 6-5 RUST_LOG 환경 변수로 애플리케이션 실행하기

RUST_LOG=info cargo run
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
#      Running `target/debug/practical-rust-book`
# [2025-09-03T11:12:58Z ERROR practical_rust_book] This is an error
# [2025-09-03T11:12:58Z INFO  practical_rust_book] This is info!
# [2025-09-03T11:12:58Z WARN  practical_rust_book] This is a warning!
# [2025-09-03T11:12:58Z INFO  warp::server] Server::run; addr=127.0.0.1:3030
# [2025-09-03T11:12:58Z INFO  warp::server] listening on http://127.0.0.1:3030