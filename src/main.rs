use std::net::SocketAddr;

use axum::{
    Router,
    routing::{delete, get, post},
};

mod handlers;
mod models;

use handlers::*;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/question", post(|body| create_question(body)))
        .route("/question/:question_id", get(|path| read_questions(path)))
        .route(
            "/question/:question_id",
            delete(|path| delete_question(path)),
        )
        .route(
            "/question/:question_id/answer",
            post(|path, body| create_answer(path, body)),
        )
        .route(
            "/question/:question_id/answer/:answer_id",
            get(|path| read_answers(path)),
        )
        .route("/answer/:answer_id", delete(|path| delete_answer(path)));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
