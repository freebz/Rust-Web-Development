// 코드 2-18 QuestionId에 FromStr 트레이트 구현하기

use std::io::{Error, ErrorKind};
use std::str::FromStr;

...

impl FromStr for QuestionId {
    type Err = std::io::Error;

    fn from_str(id: &str) -> Result<Self, Self::Err> {
        match id.is_empty() {
            false => Ok(QuestionId(id.to_string())),
            true => Err(
                Error::new(ErrorKind::InvalidInput, "No id provided")
            ),
        }
    }
}

...