use axum::{extract::{Path, State}, Json};
use uuid::Uuid;
use std::sync::Arc;
use crate::state::AppState;
use crate::domain::entity::todo::Todo;
use crate::domain::errors::AppError;
use crate::domain::service::todo_service::TodoService;
use crate::infra::repositories::sqlx_todo_repository::SqlxTodoRepository;
use crate::api::dtos::todo_dto::{CreateTodoDto, UpdateTodoDto};

fn get_service(state: AppState) -> TodoService {
    let repo = Arc::new(SqlxTodoRepository { pool: state.db_pool });
    TodoService::new(repo)
}

pub async fn list_todos(State(state): State<AppState>) -> Result<Json<Vec<Todo>>, AppError> {
    Ok(Json(get_service(state).get_all().await?))
}

pub async fn create_todo(State(state): State<AppState>, Json(payload): Json<CreateTodoDto>) -> Result<Json<Todo>, AppError> {
    Ok(Json(get_service(state).create(&payload.title).await?))
}

pub async fn update_todo(State(state): State<AppState>, Path(id): Path<Uuid>, Json(payload): Json<UpdateTodoDto>) -> Result<Json<Todo>, AppError> {
    Ok(Json(get_service(state).update(id, payload.completed).await?))
}

pub async fn delete_todo(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<(), AppError> {
    get_service(state).delete(id).await?;
    Ok(())
}