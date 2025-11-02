// 코드 11-5 src/config.rs에 test 모듈 추가하기

...
#[cfg(test)]
mod config_tests {
    use super::*;

    #[test]
    fn unset_api_key() {
        let result = std::panic::catch_unwind(|| Config::new());
        assert!(result.is_err());
    }
}