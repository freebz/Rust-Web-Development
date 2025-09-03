// 코드 4-20 start 매개변수를 usize 타입으로 파싱하기

...
async fn get_questions(
    params: HashMap<String, String>,
    store: Store,
) -> Result<impl warp::Reply, warp::Rejection> {

    if let Some(n) = params.get("start") {
        println!("{:?}", n.parse::<usize>());
    }
    ...
}
...