use async_trait::async_trait; // Change this
use uuid::Uuid;
use crate::domain::entity::todo::Todo;
use crate::domain::errors::AppError;

#[async_trait]
pub trait TodoRepository: Send + Sync {
    async fn find_all(&self) -> Result<Vec<Todo>, AppError>;
    async fn create(&self, title: &str) -> Result<Todo, AppError>;
    async fn update(&self, id: Uuid, completed: bool) -> Result<Todo, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}