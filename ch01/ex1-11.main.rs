// 코드 1-11 러스트로 작성한 TCP 서버 예제

use std::net::{TcpListener, TcpStream};

fn handle_client(stream: TcpStream) {
    // 여기서 실제적인 일을 한다
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:80")?;

    for stream in listener.incoming() {
        handle_client(stream?);
    }
    Ok(())
}