-- 예제 9-21 migration/**_extend_questions_table.up.sql 을 통해 questions 확장하기

ALTER TABLE questions
ADD COLUMN account_id serial;
