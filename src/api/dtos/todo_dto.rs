use serde::Deserialize;
#[derive(Deserialize)]
pub struct CreateTodoDto { pub title: String }
#[derive(Deserialize)]
pub struct UpdateTodoDto { pub completed: bool }