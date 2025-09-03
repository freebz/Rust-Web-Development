// 코드 5-12 main.rs 파일에 모듈을 추가하기

use warp::{
    Filter, 
    http::Method,
};

mod error;
mod store;
mod types;
mod routes;

#[tokio::main]
async fn main() {
    let store = Store::new();
    let store_filter = warp::any().map(move || store.clone());
    ...
}