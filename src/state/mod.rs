pub mod db_pool; // Ensure 'pub' is here

use crate::infra::config::Config;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db_pool: PgPool,
    pub config: Config,
}