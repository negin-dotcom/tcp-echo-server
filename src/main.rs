use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::time::timeout;
use tokio::sync::Semaphore;
use std::sync::Arc;


#[tokio::main]
async fn main()
{
    // Bind on `127.0.0.1:8080`
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    let sem = Arc::new(Semaphore::new(2));
    
    loop {
        let permit = sem.clone().acquire_owned().await.unwrap();

        let (socket, addr) = listener.accept().await.unwrap();
        println!("connected: {}", addr);

        tokio::spawn(async move {
            let _permit = permit;
            match handle(socket, addr).await {
                Ok(()) => println!("disconnected: {}", addr),
                Err(e) => println!("{} error: {}", addr, e),
            }
        });
    }
}

async fn handle(mut socket: TcpStream, addr: SocketAddr) -> std::io::Result<()>
{
    let mut buf = [0u8; 1024];
    loop {
        let n = match timeout(Duration::from_secs(10), socket.read(&mut buf)).await {
            Ok(read_result) => read_result?,
            Err(_) => {
                println!("{} idle timeout", addr);
                return Ok(());
            }
        };
        
        if n == 0 {
            return Ok(());
        }
        socket.write_all(&buf[..n]).await?;
    }
}