use crate::{AppState, models::*};
use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};

mod handlers_inner;

// ---- CRUD for Questions ----

pub async fn create_question(
    // Example of how to add state to a route. Note that we are using ".." to ignore the other fields in AppState.
    State(AppState { questions_dao, .. }): State<AppState>,
    Json(question): Json<Question>,
) -> impl IntoResponse {
    Json(QuestionDetail {
        id: "question_uuid".to_owned(),
        title: "title".to_owned(),
        description: "description".to_owned(),
        created_at: "created_at".to_owned(),
    })
}

pub async fn read_questions(
    State(AppState { questions_dao, .. }): State<AppState>,
    Path(question_id): Path<Option<String>>,
) -> impl IntoResponse {
    Json(vec![QuestionDetail {
        id: "question_uuid".to_owned(),
        title: "title".to_owned(),
        description: "description".to_owned(),
        created_at: "created_at".to_owned(),
    }])
}

pub async fn delete_question(
    State(AppState { questions_dao, .. }): State<AppState>,
    Path(question_id): Path<String>,
) {
    todo!()
}

// ---- CRUD for Answers ----

pub async fn create_answer(
    State(AppState { answers_dao, .. }): State<AppState>,
    Path(question_id): Path<String>,
    Json(answer): Json<Answer>,
) -> impl IntoResponse {
    Json(AnswerDetail {
        id: "answer_uuid".to_owned(),
        question_id: "question_uuid".to_owned(),
        content: "content".to_owned(),
        created_at: "created_at".to_owned(),
    })
}

pub async fn read_answers(
    State(AppState { answers_dao, .. }): State<AppState>,
    Path(question_id): Path<String>,
) -> impl IntoResponse {
    Json(vec![AnswerDetail {
        id: "answer_uuid".to_owned(),
        question_id: "question_uuid".to_owned(),
        content: "content".to_owned(),
        created_at: "created_at".to_owned(),
    }])
}

pub async fn delete_answer(
    State(AppState { answers_dao, .. }): State<AppState>,
    Path(answer_id): Path<String>,
) {
    todo!()
}
