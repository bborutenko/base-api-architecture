use tokio;

use config::settings::Settings;
use config::app::{run_app, init_app};
use config::database::init_db_connection;
use config::logging::setup_logging;

#[tokio::main]
async fn main() {       
    setup_logging();

    let settings = Settings::new();
    let db_conn = init_db_connection(settings.db_url()).await;

    let app = init_app();
    run_app(app, settings.app_sock_addr()).await;
}
