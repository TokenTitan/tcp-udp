use std::{error::Error, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

pub async fn run_split_client() -> Result<(), Box<dyn Error>> {
    let stream = TcpStream::connect("127.0.0.1:7878").await?;
    stream.set_nodelay(true)?;

    let (mut read_half, mut write_half) = stream.into_split();

    let writer_task = tokio::spawn(async move {
        for i in 0..5 {
            let message = format!("tick_{i}");
            let message_bytes = message.as_bytes();
            let length_header = (message_bytes.len() as u32).to_be_bytes();

            write_half.write_all(&length_header).await?;
            write_half.write_all(message_bytes).await?;

            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        Ok::<(), std::io::Error>(())
    });

    let reader_task = tokio::spawn(async move {
        for _ in 0..5 {
            let mut length_buffer = [0u8; 4];
            read_half.read_exact(&mut length_buffer).await?;

            let message_length = u32::from_be_bytes(length_buffer) as usize;

            let mut message_buffer = vec![0_u8; message_length];
            read_half.read_exact(&mut message_buffer).await?;

            let message = std::str::from_utf8(&message_buffer).map_err(std::io::Error::other)?;

            println!("[reader] got this message: {message}");
        }

        Ok::<(), std::io::Error>(())
    });

    writer_task.await??;
    reader_task.await??;

    Ok(())
}
