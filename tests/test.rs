use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

async fn send_command(stream: &mut TcpStream, args: &[&str]) -> String {
    let mut cmd = format!("*{}\r\n", args.len());
    for arg in args {
        cmd.push_str(&format!("${}\r\n{}\r\n", arg.len(), arg));
    }
    stream.write_all(cmd.as_bytes()).await.unwrap();

    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf).await.unwrap();
    String::from_utf8_lossy(&buf[..n]).to_string()
}

#[tokio::test]
async fn test_ping_and_set_get() {
    let mut stream = match TcpStream::connect("127.0.0.1:6379").await {
        Ok(s) => s,
        Err(_) => {
            return;
        }
    };
    let res = send_command(&mut stream, &["PING"]).await;
    assert_eq!(res, "+PONG\r\n");

    let res = send_command(&mut stream, &["SET", "test_key", "hello_rust"]).await;
    assert_eq!(res, "+OK\r\n");

    let res = send_command(&mut stream, &["GET", "test_key"]).await;
    assert_eq!(res, "$10\r\nhello_rust\r\n");
}

#[tokio::test]
async fn test_error_handling() {
    let mut stream = match TcpStream::connect("127.0.0.1:6379").await {
        Ok(s) => s,
        Err(_) => return,
    };

    let res = send_command(&mut stream, &["UNKNOWN_CMD"]).await;
    assert!(res.starts_with("-ERR unknown command"));

    let res = send_command(&mut stream, &["SET", "only_one_arg"]).await;
    assert!(res.starts_with("-ERR wrong number of arguments"));
}

#[tokio::test]
async fn test_database_isolation() {
    let mut stream1 = match TcpStream::connect("127.0.0.1:6379").await {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut stream2 = match TcpStream::connect("127.0.0.1:6379").await {
        Ok(s) => s,
        Err(_) => return,
    };

    let _ = send_command(&mut stream1, &["SELECT", "5"]).await;
    let res = send_command(&mut stream1, &["SET", "db_key", "value_in_5"]).await;
    assert_eq!(res, "+OK\r\n");

    let res = send_command(&mut stream2, &["GET", "db_key"]).await;
    assert_eq!(res, "$-1\r\n");
}

#[tokio::test]
async fn test_list_operations() {
    let mut stream = match TcpStream::connect("127.0.0.1:6379").await {
        Ok(s) => s,
        Err(_) => return,
    };

    let res = send_command(&mut stream, &["LPUSH", "mylist", "world"]).await;
    assert_eq!(res, ":1\r\n");

    let res = send_command(&mut stream, &["LPUSH", "mylist", "hello"]).await;
    assert_eq!(res, ":2\r\n");
}

#[tokio::test]
async fn test_blpop_blocking() {
    let mut client1 = match TcpStream::connect("127.0.0.1:6379").await {
        Ok(s) => s,
        Err(_) => return,
    };

    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        let mut client_producer = TcpStream::connect("127.0.0.1:6379").await.unwrap();
        let _ = send_command(&mut client_producer, &["LPUSH", "block_list", "unblocked_data"]).await;
    });

    let res = send_command(&mut client1, &["BLPOP", "block_list", "2.0"]).await;

    assert!(res.contains("block_list"));
    assert!(res.contains("unblocked_data"));
}