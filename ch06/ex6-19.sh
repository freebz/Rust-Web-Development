# 코드 6-19 로그가 출력되고 JSON으로 저장된다

cargo run
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.34s
#      Running `target/debug/practical-rust-book`
# {"time":"2025-09-04T10:26:03.042484+09:00","level":"ERROR","message":"This is an error","module_path":"practical_rust_book","file":"src/main.rs","line":16,"target":"practical_rust_book","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.043452+09:00","level":"INFO","message":"This is info!","module_path":"practical_rust_book","file":"src/main.rs","line":17,"target":"practical_rust_book","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.043491+09:00","level":"WARN","message":"This is a warning!","module_path":"practical_rust_book","file":"src/main.rs","line":18,"target":"practical_rust_book","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.044325+09:00","level":"INFO","message":"Server::run; addr=127.0.0.1:3030","module_path":"warp::server","file":"/Users/user/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/warp-0.3.7/src/server.rs","line":137,"target":"warp::server","thread":"main","thread_id":84653383,"mdc":{}}
# {"time":"2025-09-04T10:26:03.044401+09:00","level":"INFO","message":"listening on http://127.0.0.1:3030","module_path":"warp::server","file":"/Users/user/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/warp-0.3.7/src/server.rs","line":138,"target":"warp::server","thread":"main","thread_id":84653383,"mdc":{}}