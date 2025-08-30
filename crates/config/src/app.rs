use tokio::net::TcpListener;
use tracing::info;
use axum::{
    routing::get,
    Router,
};

pub fn init_app() -> Router {
    let app = Router::new().route("/", get(|| async {"Hello world"}));
    app
}

pub async fn run_app(app: Router, sock_addr: &String) {
    let listener = TcpListener::bind(sock_addr)
        .await
        .unwrap();

    info!(
        socket_address = sock_addr,
        "Starting app"
    );
    
    axum::serve(listener, app).await.unwrap();
}

