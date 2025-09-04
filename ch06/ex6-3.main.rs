// 코드 6-3 애플리케이션 main.rs에 첫 번째 로그 추가하기

#![warn(clippy::all)]

use handle_errors::return_error;
use warp::{http::Method, Filter};

mod routes;
mod store;
mod types;

#[tokio::main]
async fn main() {
    env_logger::init();

    log::error!("This is an error");
    log::info!("This is info!");
    log::warn!("This is a warning!");

    let store = store::Store::new();
    let store_filter = warp::any().map(move || store.clone());

    let cors = warp::cors()
        .allow_any_origin()
        .allow_header("not-in-the-request")
        .allow_methods(&[Method::PUT, Method::DELETE, Method::GET, Method::POST]);

    ...
}
