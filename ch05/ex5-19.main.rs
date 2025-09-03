// 코드 5-19 return_error를 새로운 handle-errors 크레이트에서 가져오기

use warp::{http::Method, Filter};
use handle_errors::return_error;

// mod error;
mod store;
mod types;
mod routes;

#[tokio::main]
async fn main() {
    ...
    
    let routes = get_questions
        .or(add_question)
        .or(add_answer)
        .or(update_question)
        .or(delete_question)
        .with(cors)
        .recover(return_error);
    
    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await;
}
