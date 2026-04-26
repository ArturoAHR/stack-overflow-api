// TODO: import log, pretty_env_logger, dotenv, and PgPoolOptions

use std::{env, net::SocketAddr};

use axum::{
    Router,
    routing::{delete, get, post},
};

mod handlers;
mod models;

use handlers::*;
use log::info;
use sqlx::postgres::PgPoolOptions;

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

    let records = sqlx::query("SELECT * FROM questions;")
        .execute(&pool)
        .await
        .unwrap();

    info!("********* Question Records *********");
    info!("{:?}", &records);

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
