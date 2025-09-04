# 코드 6-7 HTTP 요청이 들어올 때 웹 서버의 디버그 출력

RUST_LOG=debug cargo run
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
#      Running `target/debug/practical-rust-book`
# [2025-09-03T11:23:07Z ERROR practical_rust_book] This is an error
# [2025-09-03T11:23:07Z INFO  practical_rust_book] This is info!
# [2025-09-03T11:23:07Z WARN  practical_rust_book] This is a warning!
# [2025-09-03T11:23:07Z INFO  warp::server] Server::run; addr=127.0.0.1:3030
# [2025-09-03T11:23:07Z INFO  warp::server] listening on http://127.0.0.1:3030
# [2025-09-03T11:23:08Z DEBUG hyper::proto::h1::io] parsed 3 headers
# [2025-09-03T11:23:08Z DEBUG hyper::proto::h1::conn] incoming body is empty
# [2025-09-03T11:23:08Z DEBUG warp::filters::query] route was called without a query string, defaulting to empty
# [2025-09-03T11:23:08Z DEBUG hyper::proto::h1::io] flushed 179 bytes
# [2025-09-03T11:23:08Z DEBUG hyper::proto::h1::conn] read eof