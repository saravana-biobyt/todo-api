use async_trait::async_trait;
use crate::domain::entity::todo::Todo;
use crate::domain::traits::todo_repository::TodoRepository;
use crate::domain::errors::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub struct SqlxTodoRepository {
    pub pool: PgPool,
}

#[async_trait]
impl TodoRepository for SqlxTodoRepository {
    async fn find_all(&self) -> Result<Vec<Todo>, AppError> {
        let res = sqlx::query_as::<_, Todo>("SELECT * FROM todos ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;
        Ok(res)
    }

    async fn create(&self, title: &str) -> Result<Todo, AppError> {
        let mut tx: Transaction<'_, Postgres> = self.pool.begin().await?;
        let todo = sqlx::query_as::<_, Todo>("INSERT INTO todos (title) VALUES ($1) RETURNING *")
            .bind(title)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(todo)
    }

    async fn update(&self, id: Uuid, completed: bool) -> Result<Todo, AppError> {
        let mut tx = self.pool.begin().await?;
        let todo = sqlx::query_as::<_, Todo>("UPDATE todos SET completed = $1 WHERE id = $2 RETURNING *")
            .bind(completed)
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
        
        match todo {
            Some(t) => {
                tx.commit().await?;
                Ok(t)
            }
            None => Err(AppError::NotFound),
        }
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        let res = sqlx::query("DELETE FROM todos WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        
        if res.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }
        tx.commit().await?;
        Ok(())
    }
} // <--- Intha bracket correct-ah irukanum, extra-va iruntha delete pannidunga.