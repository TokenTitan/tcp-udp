use std::{error::Error, net::SocketAddr, time::Instant};
use tokio::net::UdpSocket;

pub async fn run_client() -> Result<(), Box<dyn Error>> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    let server_addr: SocketAddr = "127.0.0.1:7879".parse()?;

    for i in 0..5 {
        let message = format!("tick-{i}");
        let message_bytes = message.as_bytes();

        println!("[udp-client] sending tick {i}");
        let start = Instant::now();
        socket.send_to(message_bytes, server_addr).await?;

        let mut echo_buf = [0u8; 1024];
        let (len, source) = socket.recv_from(&mut echo_buf).await?;

        if source != server_addr {
            return Err(format!("received datagram from unexpected source: {source}").into());
        }

        let echo = std::str::from_utf8(&echo_buf[..len])?;
        let elapsed = start.elapsed().as_micros();
        println!("[udp-client] echo '{echo}' round_trip={elapsed}µs");
    }

    Ok(())
}
