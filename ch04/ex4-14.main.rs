// 코드 4-14 get_questions 경로 핸들러로 저장소에서 질문 읽기

// use std::str::FromStr;
// use std::io::{Error, ErrorKind};
...
// Clone 트레이트를 추가해서
// get_questions 함수에서 사용
#[derive(Deserialize, Serialize, Debug, Clone)]
struct Question {
    id: QuestionId,
    title: String,
    content: String,
    tags: Option<Vec<String>>,
}

// impl Question {
//     fn new(
//         id: QuestionId,
//         title: String,
//         content: String,
//         tags: Option<Vec<String>>)
//     -> Self {
//         Question {
//             id,
//             title,
//             content,
//             tags,
//         }
//     }
// }
...
// #[derive(Debug)]
// struct InvalidId;
// impl Reject for InvalidId {}

// impl FromStr for QuestionId {
//     type Err = std::io::Error;

//     fn from_str(id: &str) -> Result<Self, Self::Err> {
//         match id.is_empty() {
//             false => Ok(QuestionId(id.to_string())),
//             true => Err(
//                 Error::new(ErrorKind::InvalidInput, "No id provided")
//             ),
//         }
//     }
// }


async fn get_questions(store: Store) -> Result<impl Reply, Rejection> {
    // let question = Question::new(
    //     QuestionId::from_str("1").expect("No id provided"),
    //     "First Question".to_string(),
    //     "Content of question".to_string(),
    //     Some(vec!["faq".to_string()]),
    // );

    // match question.id.0.parse::<i32>() {
    //     Err(_) => {
    //         Err(warp::reject::custom(InvalidId))
    //     },
    //     Ok(_) => {
    //         Ok(warp::reply::json(
    //             &question
    //         ))
    //     }
    // }

    let res: Vec<Question> = store.questions.values().cloned().collect();
    Ok(warp::reply::json(&res))
}

async fn return_error(r: Rejection) -> Result<impl Reply, Rejection> {
    if let Some(error) = r.find::<CorsForbidden>() {
        Ok(warp::reply::with_status(
            error.to_string(),
            StatusCode::FORBIDDEN,
        ))
    // } else if let Some(InvalidId) = r.find::<InvalidId>() {
    //     Ok(warp::reply::with_status(
    //         "No valid IO presented".to_string(),
    //         StatusCode::UNPROCESSABLE_ENTITY,
    //     ))
    } else {
        Ok(warp::reply::with_status(
            "Route not found".to_string(),
            StatusCode::NOT_FOUND,
        ))
    }
}
...