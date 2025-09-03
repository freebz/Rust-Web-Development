// 코드 4-18 매개변수에 값이 들어 있는지 패턴 검사하기

...
async fn get_questions(
    params: HashMap<String, String>,
    store: Store
) -> Result<impl Reply, Rejection> {
    match params.get("start") {
        Some(start) => println!("{}", start),
        None => println!("No start value"),
    }
    // println!("{:?}", params);
    
    ...
}
...