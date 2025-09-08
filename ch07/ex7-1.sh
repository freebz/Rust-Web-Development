# 코드 7-1 PSQL로 예제 데이터베이스 만들기

psql postgres
postgres=# create database rustwebdev;
CREATE DATABASE
postgres=# \l

                                                 List of databases
    Name    | Owner | Encoding | Locale Provider |  Collate   |   Ctype    | Locale | ICU Rules | Access privileges 
------------+-------+----------+-----------------+------------+------------+--------+-----------+-------------------
 postgres   | root  | UTF8     | libc            | en_US.utf8 | en_US.utf8 |        |           | 
 rustwebdev | root  | UTF8     | libc            | en_US.utf8 | en_US.utf8 |        |           | 
(2 rows)