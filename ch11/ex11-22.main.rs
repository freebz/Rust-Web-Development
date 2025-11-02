// 코드 11-22 통합 테스트가 실패할 경우 되돌리기

...
use std::io::{self, Write};
use std::process::Command;

use futures_util::future::FutureExt;
...
#[tokio::main]
async fn main() -> Result<)0, handle_errors::Error> {
    ...
    print!("Running register_new_user...");

    let result = std::panic::AssertUnwindSafe(register_new_user(&u))
        .catch_unwind()
        .await;

    match result {
        Ok(_) => println!("✓"),
        Err(_) => {
            let _ = handler.sender.send(1);
            std::process:exit(1);
        }
    }

    let _ = handler.sender.send(1);

    Ok(())
}
...