-- 코드 9-6 migrations/**_create_account_table_up.sql에 마이그레이션 작성하기

CREATE TABLE IF NOT EXISTS accounts (
    id serial NOT NULL,
    email VARCHAR(255) NOT NULL PRIMARY KEY,
    password VARCHAR(255) NOT NULL
);