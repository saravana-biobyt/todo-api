use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database_url: String,
    pub server_port: u16,
}

impl Config {
    pub fn load() -> Self {
        let yaml_str = fs::read_to_string("config.yaml").expect("config.yaml missing");
        serde_yml::from_str(&yaml_str).expect("Failed to parse config.yaml")
    }
}