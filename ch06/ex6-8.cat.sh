# 코드 6-8 stderrfㅡㄹ 로그 파일로 리디렉션하기

cat logs.txt
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.34s
#      Running `target/debug/practical-rust-book`
# [2025-09-04T00:12:05Z ERROR practical_rust_book] This is an error
# [2025-09-04T00:12:05Z INFO  practical_rust_book] This is info!
# [2025-09-04T00:12:05Z WARN  practical_rust_book] This is a warning!
# [2025-09-04T00:12:05Z INFO  warp::server] Server::run; addr=127.0.0.1:3030
# [2025-09-04T00:12:05Z INFO  warp::server] listening on http://127.0.0.1:3030