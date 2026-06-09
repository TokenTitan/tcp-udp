use std::error::Error;
use tokio::net::UdpSocket;

pub async fn run_udp_server() -> Result<(), Box<dyn Error>> {
    let socket = UdpSocket::bind("127.0.0.1:7879").await?;

    println!("[udp-server] listening on 7879");

    loop {
        let mut buf = [0u8; 1024];
        let (len, src) = socket.recv_from(&mut buf).await?;

        socket.send_to(&buf[..len], src).await?;

        let message = std::str::from_utf8(&buf[..len])?;
        println!("[udp-server] {src} sent: {message}");
    }
}
