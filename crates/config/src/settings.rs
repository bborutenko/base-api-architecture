use std::env::var;

use dotenvy::dotenv;
use tracing::debug;

pub struct Settings {
    db_url: String,
    app_sock_addr: String,
}

impl Settings {
    pub fn new() -> Settings {
        dotenv().ok();

        let db_url = var("DATABASE_URL")
                .expect(&env_err_msg("DATABASE_URL"));
        let app_sock_addr = var("APP_SOCKET_ADDRESS")
                .expect(&env_err_msg("APP_SOCKET_ADDRESS"));

        debug!(
            DATABASE_URL = db_url,
            APP_SOCKET_ADDRESS = app_sock_addr,
            "Taking enviroments"
        );

        Settings { 
            db_url, app_sock_addr,
        }
    }

    pub fn db_url(&self) -> &String {
        &self.db_url
    }

    pub fn app_sock_addr(&self) -> &String {
        &self.app_sock_addr
    }
}

fn env_err_msg(env: &str) -> String {
    format!("{} must be set", env)
}
