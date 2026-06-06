use phase2_tcp::*;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let config = config::Config::from_env().expect("Failed to load config");

    let listener = TcpListener::bind(config.addr()).await.unwrap();

    let server = server::run_server(config);

    axum::serve(listener, server).await.unwrap();
}
