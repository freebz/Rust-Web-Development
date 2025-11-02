// 코드 11-16 authentication.rs에 crate 키워드로 라이브러리를 가져오기

use std::{env, future};

use chrono::prelude::*;

use argon2::{self, Config};
use rand::Rng;
use warp::http::StatusCode;
use warp::Filter;

use crate::store::Store;
use crate::types::account::{Account, AccountId, Session};

pub async fn register(store: Store, account: Account) -> Result<impl warp::Reply, warp::Rejection> {
    let hashed_password = hash_password(account.password.as_bytes());
...