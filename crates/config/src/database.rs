use tracing::debug;
use sea_orm::{Database, DatabaseConnection};
use tokio::time::{timeout, Duration};


pub async fn init_db_connection(url: &String) -> DatabaseConnection {
    let conn = timeout(
        Duration::from_secs(1), Database::connect(url)
    ).await.unwrap().unwrap();
    debug!("Connection created successfully");
    conn
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::var;

    use tokio;
    use sea_orm::DbErr;
    use dotenvy::dotenv;

    #[tokio::test]
    async fn test_connection_validity() {
        dotenv().ok();
        let url = var("DATABASE_URL")
            .expect("DATABASE_URL must be set");

        let db = init_db_connection(&url).await;

        assert!(db.ping().await.is_ok());

        let _ = db.clone().close().await;

        assert!(matches!(
               db.ping().await, Err(DbErr::ConnectionAcquire(_))
        ));
    }
}
