use async_trait::async_trait;
use sqlx::{Error, PgPool, QueryBuilder, types::Uuid};

use crate::models::{DBError, Question, QuestionDetail, postgres_error_codes};

#[async_trait]
pub trait QuestionsDao {
    async fn create_question(&self, question: Question) -> Result<QuestionDetail, DBError>;
    async fn delete_question(&self, question_uuid: String) -> Result<(), DBError>;
    async fn get_questions(
        &self,
        question_id: Option<String>,
    ) -> Result<Vec<QuestionDetail>, DBError>;
}

pub struct QuestionsDaoImpl {
    db: PgPool,
}

impl QuestionsDaoImpl {
    pub fn new(db: PgPool) -> Self {
        QuestionsDaoImpl { db }
    }
}

#[async_trait]
impl QuestionsDao for QuestionsDaoImpl {
    async fn create_question(&self, question: Question) -> Result<QuestionDetail, DBError> {
        let record = sqlx::query!(
            "INSERT INTO questions (title, description) \
            VALUES ($1, $2) \
            RETURNING * \
            ",
            &question.title,
            &question.description
        )
        .fetch_one(&self.db)
        .await
        .map_err(|e| DBError::Other(Box::new(e)))?;

        Ok(QuestionDetail {
            id: record.id.into(),
            title: record.title,
            description: record.description,
            created_at: record.created_at.to_string(),
        })
    }

    async fn delete_question(&self, question_id: String) -> Result<(), DBError> {
        let uuid = sqlx::types::Uuid::parse_str(&question_id)
            .map_err(|_| DBError::InvalidUUID(question_id))?;

        sqlx::query!("DELETE FROM questions WHERE id = $1", uuid)
            .execute(&self.db)
            .await
            .map_err(|e| DBError::Other(Box::new(e)))?;

        Ok(())
    }

    async fn get_questions(
        &self,
        question_id: Option<String>,
    ) -> Result<Vec<QuestionDetail>, DBError> {
        let uuid: Option<Uuid> = if let Some(id) = question_id {
            Some(sqlx::types::Uuid::parse_str(&id).map_err(|_| DBError::InvalidUUID(id))?)
        } else {
            None
        };

        let records = sqlx::query!(
            "SELECT * FROM questions WHERE ($1::uuid IS null OR id = $1::uuid)",
            uuid
        )
        .fetch_all(&self.db)
        .await
        .map_err(|e| DBError::Other(Box::new(e)))?;

        let questions = records
            .iter()
            .map(|record| QuestionDetail {
                id: record.id.into(),
                title: record.title.clone(),
                description: record.description.clone(),
                created_at: record.created_at.to_string(),
            })
            .collect();

        Ok(questions)
    }
}
