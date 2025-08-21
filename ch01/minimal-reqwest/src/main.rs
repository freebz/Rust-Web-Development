// 코드 1-12 HTTP GET 요청을 러스트에서 비동기적으로 보내기(chapter_01/minimal-reqwest/src/main.rs)

use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let resp = reqwest::get("https://httpbin.org/ip")
        .await?
        .json::<HashMap<String, String>>()
        .await?;
    println!("{:#?}", resp);
    Ok(())
}
