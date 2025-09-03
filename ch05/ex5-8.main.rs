// 코드 5-8 error 모듈을 종속성 트리에 추가하여 main.rs에 넣기

...
use std::sync::Arc;
use tokio::sync::RwLock;

mod error;
...