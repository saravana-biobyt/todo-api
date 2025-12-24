use axum::{routing::{get, post, patch, delete}, Router};
use crate::api::handlers::todo_handler::*;
use crate::state::AppState;

pub fn todo_routes() -> Router<AppState> {
    Router::new()
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{id}", patch(update_todo).delete(delete_todo))
}