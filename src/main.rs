mod api;
mod domain;
mod infra;
mod state;

use std::net::SocketAddr;
use crate::infra::config::Config;
use crate::state::{db_pool, AppState};

#[tokio::main]
async fn main() {
    let config = Config::load();
    let pool = db_pool::create_pool(&config.database_url).await;
    let state = AppState { db_pool: pool, config: config.clone() };

    let app = api::routes::todo_routes::todo_routes().with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.server_port));
    println!("Server started at http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}