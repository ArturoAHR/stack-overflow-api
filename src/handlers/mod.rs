use crate::{AppState, handlers::handlers_inner::HandlerError, models::*};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

mod handlers_inner;

impl IntoResponse for handlers_inner::HandlerError {
    fn into_response(self) -> axum::response::Response {
        match self {
            handlers_inner::HandlerError::BadRequest(msg) => {
                (StatusCode::BAD_REQUEST, msg).into_response()
            }
            handlers_inner::HandlerError::InternalError(msg) => {
                (StatusCode::INTERNAL_SERVER_ERROR, msg).into_response()
            }
        }
    }
}

// ---- CRUD for Questions ----

pub async fn create_question(
    // Example of how to add state to a route. Note that we are using ".." to ignore the other fields in AppState.
    State(AppState { questions_dao, .. }): State<AppState>,
    Json(question): Json<Question>,
) -> Result<impl IntoResponse, impl IntoResponse> {
    let created_question =
        handlers_inner::create_question(question, questions_dao.as_ref()).await?;

    Ok::<axum::Json<QuestionDetail>, HandlerError>(axum::Json(created_question))
}

pub async fn read_questions(
    State(AppState { questions_dao, .. }): State<AppState>,
) -> Result<impl IntoResponse, impl IntoResponse> {
    let questions = handlers_inner::read_questions(None, questions_dao.as_ref()).await?;

    Ok::<axum::Json<Vec<QuestionDetail>>, HandlerError>(axum::Json(questions))
}

pub async fn read_question(
    State(AppState { questions_dao, .. }): State<AppState>,
    Path(question_id): Path<String>,
) -> Result<impl IntoResponse, impl IntoResponse> {
    let questions =
        handlers_inner::read_questions(Some(question_id), questions_dao.as_ref()).await?;

    Ok::<axum::Json<Vec<QuestionDetail>>, HandlerError>(axum::Json(questions))
}

pub async fn delete_question(
    State(AppState { questions_dao, .. }): State<AppState>,
    Path(question_id): Path<String>,
) -> Result<(), impl IntoResponse> {
    handlers_inner::delete_question(QuestionId { id: question_id }, questions_dao.as_ref()).await?;

    Ok::<(), HandlerError>(())
}

// ---- CRUD for Answers ----

pub async fn create_answer(
    State(AppState { answers_dao, .. }): State<AppState>,
    Path(question_id): Path<String>,
    Json(create_answer): Json<CreateAnswer>,
) -> Result<impl IntoResponse, impl IntoResponse> {
    let created_answer = handlers_inner::create_answer(
        Answer {
            question_id,
            content: create_answer.content,
        },
        answers_dao.as_ref(),
    )
    .await?;

    Ok::<axum::Json<AnswerDetail>, HandlerError>(axum::Json(created_answer))
}

pub async fn read_answers(
    State(AppState { answers_dao, .. }): State<AppState>,
    Path(question_id): Path<String>,
) -> Result<impl IntoResponse, impl IntoResponse> {
    let answers =
        handlers_inner::read_answers(QuestionId { id: question_id }, answers_dao.as_ref()).await?;

    Ok::<axum::Json<Vec<AnswerDetail>>, HandlerError>(axum::Json(answers))
}

pub async fn delete_answer(
    State(AppState { answers_dao, .. }): State<AppState>,
    Path(answer_id): Path<String>,
) -> Result<(), impl IntoResponse> {
    handlers_inner::delete_answer(AnswerId { id: answer_id }, answers_dao.as_ref()).await?;

    Ok::<(), HandlerError>(())
}
