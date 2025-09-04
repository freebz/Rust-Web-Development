// 코드 6-11 main.rs에서 log4rs 초기화하기

...
#[tokio::main]
async fn main() {
    log4rs::init_file("log4rs.yaml", Default::default()).unwrap();

    log::error!("This is an error");
    log::info!("This is info!");
    log::warn!("This is a warning!");
    ...
}