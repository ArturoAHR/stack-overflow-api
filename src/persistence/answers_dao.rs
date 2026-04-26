use std::borrow::Cow;

use async_trait::async_trait;
use sqlx::{Error, PgPool};

use crate::models::{Answer, AnswerDetail, DBError, postgres_error_codes};

#[async_trait]
pub trait AnswersDao {
    async fn create_answer(&self, answer: Answer) -> Result<AnswerDetail, DBError>;
    async fn delete_answer(&self, answer_uuid: String) -> Result<(), DBError>;
    async fn get_answers(&self, question_uuid: String) -> Result<Vec<AnswerDetail>, DBError>;
}

pub struct AnswersDaoImpl {
    db: PgPool,
}

impl AnswersDaoImpl {
    pub fn new(db: PgPool) -> Self {
        AnswersDaoImpl { db }
    }
}

#[async_trait]
impl AnswersDao for AnswersDaoImpl {
    async fn create_answer(&self, answer: Answer) -> Result<AnswerDetail, DBError> {
        let uuid = sqlx::types::Uuid::parse_str(&answer.question_id)
            .map_err(|_| DBError::InvalidUUID(answer.question_id))?;

        let record = sqlx::query!(
            "INSERT INTO answers (question_id, content) \
            VALUES ($1, $2) \
            RETURNING *; \
            ",
            &uuid,
            &answer.content
        )
        .fetch_one(&self.db)
        .await
        .map_err(|e| match &e {
            Error::Database(db_err) => {
                let code = db_err.code().unwrap_or(Cow::from("no code"));

                if code == postgres_error_codes::FOREIGN_KEY_VIOLATION {
                    DBError::InvalidUUID(e.to_string())
                } else {
                    DBError::Other(Box::new(e))
                }
            }
            _ => DBError::Other(Box::new(e)),
        })?;

        Ok(AnswerDetail {
            id: record.id.into(),
            question_id: record.question_id.into(),
            content: record.content,
            created_at: record.created_at.to_string(),
        })
    }

    async fn delete_answer(&self, answer_id: String) -> Result<(), DBError> {
        let uuid = sqlx::types::Uuid::parse_str(&answer_id)
            .map_err(|_| DBError::InvalidUUID(answer_id))?;

        sqlx::query!("DELETE FROM answers WHERE id = $1", uuid)
            .execute(&self.db)
            .await
            .map_err(|e| DBError::Other(Box::new(e)))?;

        Ok(())
    }

    async fn get_answers(&self, question_id: String) -> Result<Vec<AnswerDetail>, DBError> {
        let uuid = sqlx::types::Uuid::parse_str(&question_id)
            .map_err(|_| DBError::InvalidUUID(question_id))?;

        let records = sqlx::query!("SELECT * FROM answers WHERE question_id = $1", uuid)
            .fetch_all(&self.db)
            .await
            .map_err(|e| DBError::Other(Box::new(e)))?;

        let answers = records
            .iter()
            .map(|record| AnswerDetail {
                id: record.id.into(),
                question_id: record.question_id.into(),
                content: record.content.clone(),
                created_at: record.created_at.to_string(),
            })
            .collect();

        Ok(answers)
    }
}
