// src/config.rs

use std::env;
use std::sync::OnceLock;

pub static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Debug)]
pub struct Config {
    pub port: u16,
    pub cache_dir: Option<String>,
}

impl Config {
    // Initialize from environment variables
    pub fn init() {
        // Load the .env file (if it exists)
        dotenv::dotenv().ok();

        let config = Config {
            // Default port 30001
            port: env::var("CHEM_PORT")
                .unwrap_or_else(|_| "30001".to_string())
                .parse()
                .expect("CHEM_PORT must be a number"),

            // Cache directory, set to None if not specified.
            cache_dir: env::var("CHEM_CACHE_DIR").ok().filter(|s| !s.is_empty()),
        };

        // Set global configuration
        CONFIG
            .set(config)
            .expect("Config has already been initialized");
    }

    // Shortcut to get global configuration
    pub fn global() -> &'static Config {
        CONFIG.get().expect("Config is not initialized")
    }
}
