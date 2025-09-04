# 코드 6-12 로거 변경 후 터미널 출력

cargo run
#    Compiling practical-rust-book v0.1.0 (/private/tmp/warp_server)
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.56s
#      Running `target/debug/practical-rust-book`
# 2025-09-04T09:34:00.314160+09:00 ERROR practical_rust_book - This is an error
# 2025-09-04T09:34:00.314323+09:00 INFO practical_rust_book - This is info!
# 2025-09-04T09:34:00.314334+09:00 WARN practical_rust_book - This is a warning!
# 2025-09-04T09:34:00.315073+09:00 INFO warp::server - Server::run; addr=127.0.0.1:3030
# 2025-09-04T09:34:00.315088+09:00 INFO warp::server - listening on http://127.0.0.1:3030