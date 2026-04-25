use crate::models::*;
use axum::{Json, extract::Path, response::IntoResponse};

// ---- CRUD for Questions ----

pub async fn create_question(Json(question): Json<Question>) -> impl IntoResponse {
    todo!()
}

pub async fn read_questions(Path(question_id): Path<Option<String>>) -> impl IntoResponse {
    todo!()
}

pub async fn delete_question(Path(question_id): Path<String>) {
    todo!()
}

// ---- CRUD for Answers ----

pub async fn create_answer(
    Path(question_id): Path<String>,
    Json(answer): Json<Answer>,
) -> impl IntoResponse {
    todo!()
}

pub async fn read_answers(
    Path((question_id, answer_id)): Path<(String, Option<String>)>,
) -> impl IntoResponse {
    todo!()
}

pub async fn delete_answer(Path(answer_id): Path<String>) {
    todo!()
}
