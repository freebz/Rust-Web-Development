// 코드 11-17 src/lib.rs 안에 서버에 oneshot 채널을 추가하기

#![warn(clippy::all)]

use handle_errors;
use tokio::sync::{oneshot, oneshot::Sender};
use tracing_subscriber::fmt::format::FmtSpan;
use warp::{http::Method, Filter};
...

pub struct OneshotHandler {
    pub sender: Sender<i32>,
}
...

pub async fn run(config: config::Config, store: store::Store) {
    let routes = build_routes(store).await;
    warp::serve(routes).run(([127, 0, 0, 1], config.port)).await;
}

pub async fn oneshot(store: store::Store) -> OneshotHandler {
    let routes = build_routes(store).await;
    let (tx, rx) = oneshot::channel::<i32>();

    let socket: std::net::SocketAddr = "127.0.0.1:3030".
        to_string().parse().expect("Not a valid address");
    
    let (_, server) = warp::serve(routes).
        bind_with_graceful_shutdown(socket, async {
            rx.await.ok();
    });

    tokio::task::spawn(server);

    OneshotHandler {sender: tx}
}