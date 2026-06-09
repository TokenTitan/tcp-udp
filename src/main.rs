use phase2_tcp::{client_split, server, udp_client, udp_server};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_task = tokio::spawn(async {
        if let Err(error) = server::run_server().await {
            eprintln!("[server] error: {error}");
        }
    });

    let udp_server_task = tokio::spawn(async {
        if let Err(error) = udp_server::run_udp_server().await {
            eprintln!("[udp_server] error: {error}");
        }
    });

    tokio::time::sleep(Duration::from_millis(50)).await;
    let client_result = client_split::run_split_client().await;
    let udp_client_result = udp_client::run_client().await;

    server_task.abort();
    udp_server_task.abort();

    let _ = server_task.await;
    let _ = udp_server_task.await;

    client_result?;
    udp_client_result?;

    Ok(())
}
