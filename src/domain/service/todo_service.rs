use std::sync::Arc;
use uuid::Uuid;
use crate::domain::entity::todo::Todo;
use crate::domain::traits::todo_repository::TodoRepository;
use crate::domain::errors::AppError;

pub struct TodoService {
    pub repo: Arc<dyn TodoRepository>,
}

impl TodoService {
    pub fn new(repo: Arc<dyn TodoRepository>) -> Self { Self { repo } }
    pub async fn get_all(&self) -> Result<Vec<Todo>, AppError> { self.repo.find_all().await }
    pub async fn create(&self, title: &str) -> Result<Todo, AppError> { self.repo.create(title).await }
    pub async fn update(&self, id: Uuid, completed: bool) -> Result<Todo, AppError> { self.repo.update(id, completed).await }
    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> { self.repo.delete(id).await }
}