# 코드 6-20 HTTP GET 로그가 JSON으로 형식화되지 않았다.

cargo run
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.34s
#      Running `target/debug/practical-rust-book`
# {"time":"2025-09-04T10:26:03.042484+09:00","level":"ERROR","message":"This is an error","module_path":"practical_rust_book","file":"src/main.rs","line":16,"target":"practical_rust_book","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.043452+09:00","level":"INFO","message":"This is info!","module_path":"practical_rust_book","file":"src/main.rs","line":17,"target":"practical_rust_book","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.043491+09:00","level":"WARN","message":"This is a warning!","module_path":"practical_rust_book","file":"src/main.rs","line":18,"target":"practical_rust_book","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.044325+09:00","level":"INFO","message":"Server::run; addr=127.0.0.1:3030","module_path":"warp::server","file":"/Users/user/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/warp-0.3.7/src/server.rs","line":137,"target":"warp::server","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.044401+09:00","level":"INFO","message":"listening on http://127.0.0.1:3030","module_path":"warp::server","file":"/Users/user/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/warp-0.3.7/src/server.rs","line":138,"target":"warp::server","thread":"main","thread_id":84653383,"mdc":{}}
# GET /questions 200 OK 119.667µs from 127.0.0.1:54765 with {"host": "localhost:3030", "user-agent": "curl/8.7.1", "accept": "*/*"}