// 코드 6-14 docs.rs에서 발췌한 Warp의 사용자 정의 로그의 예

use warp::Filter;

let log = warp::log::custom(|info| {
    // Use a log macro, or slog, or println, or whatever!
    // 로그 매크로 또는 slog나 println!을 사용한다.
    eprintln!(
        "{} {} {}",
        info.method(),
        info.path(),
        info.status(),
    );
});
let route = warp::any()
    .map(warp::reply)
    .with(log);