use tokio::net::TcpListener;

pub async fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:7878").await?;
    println!("[server] listening on 127.0.0.1:7878");

    let (_stream, addr) = listener.accept().await?;
    println!("[server] connection from {addr}");

    Ok(())
}
