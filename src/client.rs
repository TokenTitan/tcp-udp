use std::error::Error;
use std::time::Instant;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub async fn run_client() -> Result<(), Box<dyn Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:7878").await?;
    stream.set_nodelay(true)?;

    for i in 0..5 {
        let message = format!("tick_{i}");
        let message_bytes = message.as_bytes();
        let length_header = (message_bytes.len() as u32).to_be_bytes();
        let start = Instant::now();

        stream.write_all(&length_header).await?;
        stream.write_all(message_bytes).await?;

        let mut echo_length_header = [0_u8; 4];
        stream.read_exact(&mut echo_length_header).await?;

        let echo_length = u32::from_be_bytes(echo_length_header) as usize;
        let mut echo_buffer = vec![0_u8; echo_length];
        stream.read_exact(&mut echo_buffer).await?;

        let echo_message = std::str::from_utf8(&echo_buffer)?;
        let elapsed = start.elapsed().as_micros();
        println!("[client] echo '{echo_message}' round_trip={elapsed}µs");
    }

    println!("[client] done");
    Ok(())
}
