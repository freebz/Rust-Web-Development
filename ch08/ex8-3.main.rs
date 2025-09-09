// 코드 8-3 API 엔드포인트로 POST 보내기

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let res = client
        .post("https://api.apilayer.com/bad_words?censor_character=*")
        .header("apikey", "xxxxxxxx")
        .body("a list with shit words")
        .send()
        .await?
        .text()
        .await?;

    println!("{:?}", res);
    
    Ok(())
}
