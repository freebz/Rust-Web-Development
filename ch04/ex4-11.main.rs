// 코드 4-11 서버 시작 전에 저장소의 새 인스턴스 생성하기

#[tokio::main]
async fn main() {
    let store = Store::new();
    ...
}
