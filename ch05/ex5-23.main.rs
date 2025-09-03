// 코드 5-23 클리피 규칙을 main.rs 파일에 추가하기

#![warn(
    clippy::all,
)]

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
    let store = store::Store::new();
    let store_filter = warp::any().map(move || store.clone());
    let get_questions = warp::get()
        ...
        .and_then(routes::question::get_questions);
    
    let update_question = warp::put()
        ...
        .and_then(routes::question::update_question);

    let delete_question = warp::delete()
        ...
        .and_then(routes::question::delete_question);

    let add_question = warp::post()
        ...
        .and_then(routes::question::add_question);
    
    let add_answer = warp::post()
        ...
        .and_then(routes::answer::add_answer);
}
