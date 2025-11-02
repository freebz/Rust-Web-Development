// 코드 11-7 환경변수가 간섭하지 않도록 두 config 테스트 결합하기

...
    #[test]
    fn unset_and_set_api_key() {
        // 환경 변수가 설정되지 않음
        let result = std::panic::catch_unwind(|| Config::new());
        assert!(result.is_err());

        // 이제 설정됨
        set_env();

        let expected = Config {
            log_level: "warn".to_string(),
            port: 8080,
            db_user: "user".to_string(),
            db_password: "pass".to_string(),
            db_host: "localhost".to_string(),
            db_port: 5432,
            db_name: "restwebdev".to_string(),
        };

        let config = Config::new().unwrap();

        assert_eq!(config, expected);
    }