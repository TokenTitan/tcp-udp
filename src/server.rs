use std::error::Error;
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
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
    mut stream: TcpStream,
    addr: SocketAddr,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    loop {
        let mut buffer = [0_u8; 4];

        match stream.read_exact(&mut buffer).await {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(error.into()),
        }

        let message_length = u32::from_be_bytes(buffer) as usize;
        let mut message_buffer = vec![0_u8; message_length];

        stream.read_exact(&mut message_buffer).await?;

        let message = std::str::from_utf8(&message_buffer)?;
        println!("[server] {addr} sent: {message}");
        stream.write_all(&buffer).await?;
        stream.write_all(&message_buffer).await?;
    }

    Ok(())
}
