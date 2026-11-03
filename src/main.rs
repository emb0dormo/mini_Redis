mod db;
mod protocol;
mod server;

use clap::Parser;
use std::sync::Arc;
use tokio::net::TcpListener;
use db::SharedState;
use server::handle_client;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = 6379)]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let addr = format!("127.0.0.1:{}", args.port);

    let listener = TcpListener::bind(&addr).await?;
    println!("Micro-Redis server listening on {}", addr);

    let shared_state = Arc::new(SharedState::new());

    loop {
        let (socket, remote_addr) = listener.accept().await?;
        println!("Accepted connection from {}", remote_addr);
        let state = Arc::clone(&shared_state);

        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, state).await {
                eprintln!("Error handling client {}: {}", remote_addr, e);
            }
        });
    }
}