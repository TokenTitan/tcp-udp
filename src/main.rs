use phase2_tcp::{client_split, server};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_task = tokio::spawn(async {
        if let Err(error) = server::run_server().await {
            eprintln!("[server] error: {error}");
        }
    });

    tokio::time::sleep(Duration::from_millis(50)).await;
    let client_result = client_split::run_split_client().await;

    server_task.abort();
    client_result?;

    Ok(())
}
