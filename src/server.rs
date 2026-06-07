use std::error::Error;
use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};

pub async fn run_server() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:7878").await?;
    println!("[server] listening on 127.0.0.1:7878");

    loop {
        let (stream, addr) = listener.accept().await?;
        stream.set_nodelay(true)?;

        tokio::spawn(async move {
            if let Err(error) = handle_connection(stream, addr).await {
                println!("[server] connection error: {error}");
            }
        });
    }
}

async fn handle_connection(
    _stream: TcpStream,
    addr: SocketAddr,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    println!("[server] handling {addr}");
    Ok(())
}
