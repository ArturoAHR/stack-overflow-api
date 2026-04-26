// TODO: import log, pretty_env_logger, dotenv, and PgPoolOptions

use std::{env, sync::Arc};

use axum::{
    Router,
    routing::{delete, get, post},
};

mod handlers;
mod models;
mod persistence;

use handlers::*;
use sqlx::postgres::PgPoolOptions;

use crate::persistence::{
    answers_dao::{AnswersDao, AnswersDaoImpl},
    questions_dao::{QuestionsDao, QuestionsDaoImpl},
};

#[derive(Clone)]
pub struct AppState {
    pub questions_dao: Arc<dyn QuestionsDao + Send + Sync>,
    pub answers_dao: Arc<dyn AnswersDao + Send + Sync>,
}

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    dotenvy::dotenv().unwrap();

    let database_url =
        env::var("DATABASE_URL").expect("Couldn't access DATABASE_URL environment variable.");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Couldn't connect to the database.");

    let questions_dao = QuestionsDaoImpl::new(pool.clone());
    let answers_dao = AnswersDaoImpl::new(pool.clone());

    let app_state = AppState {
        questions_dao: Arc::new(questions_dao),
        answers_dao: Arc::new(answers_dao),
    };

    let app = Router::new()
        .route("/question", post(create_question))
        .route("/question", get(read_questions))
        .route("/question/:question_id", get(read_question))
        .route("/question/:question_id", delete(delete_question))
        .route("/question/:question_id/answer", post(create_answer))
        .route("/question/:question_id/answer", get(read_answers))
        .route("/answer/:answer_id", delete(delete_answer))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
