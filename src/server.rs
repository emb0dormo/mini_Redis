use crate::db::{RedisValue, SharedState};
use crate::protocol::parse_resp_command;
use bytes::BytesMut;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub async fn handle_client(mut socket: TcpStream, state: Arc<SharedState>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut buf = BytesMut::with_capacity(1024);
    let mut selected_db: usize = 0;
    let mut can_select = true;

    loop {
        let n = socket.read_buf(&mut buf).await?;
        if n == 0 {
            return Ok(());
        }

        while let Some(command) = parse_resp_command(&mut buf)? {
            let response = execute_command(&command, &state, &mut selected_db, &mut can_select).await;
            socket.write_all(&response).await?;
        }
    }
}

async fn execute_command(
    args: &[String],
    state: &Arc<SharedState>,
    selected_db: &mut usize,
    can_select: &mut bool,
) -> Vec<u8> {
    if args.is_empty() {
        return "-ERR empty command\r\n".into();
    }

    let cmd = args[0].to_uppercase();


    if cmd == "PING" {
        return if args.len() > 1 {
            format!("${}\r\n{}\r\n", args[1].len(), args[1]).into_bytes()
        } else {
            "+PONG\r\n".into()
        };
    } 

    if cmd == "SELECT" {
        if !*can_select {
            return "-ERR SELECT is only allowed at the start of a session\r\n".into();
        }
        if args.len() != 2 {
            return "-ERR wrong number of arguments for 'select'\r\n".into();
        }
        match args[1].parse::<usize>() {
            Ok(db_idx) if db_idx < 16 => {
                *selected_db = db_idx;
                return "+OK\r\n".into();
            }
            _ => return "-ERR DB index is out of range\r\n".into(),
        }
    }

    *can_select = false;
    let db_mutex = &state.dbs[*selected_db];

    match cmd.as_str() {
        "SET" => {
            if args.len() != 3 {
                return "-ERR wrong number of arguments for 'set'\r\n".into();
            }
            let mut db = db_mutex.lock().await;
            db.map.insert(args[1].clone(), RedisValue::String(args[2].clone()));
            "+OK\r\n".into()
        }
        "GET" => {
            if args.len() != 2 {
                return "-ERR wrong number of arguments for 'get'\r\n".into();
            }
            let db = db_mutex.lock().await;
            match db.map.get(&args[1]) {
                Some(RedisValue::String(s)) => format!("${}\r\n{}\r\n", s.len(), s).into_bytes(),
                Some(RedisValue::List(_)) => "-WRONGTYPE Operation against a key holding the wrong kind of value\r\n".into(),
                None => "$-1\r\n".into(),
            }
        }
        "EXISTS" => {
            if args.len() < 2 {
                return "-ERR wrong number of arguments for 'exists'\r\n".into();
            }
            let db = db_mutex.lock().await;
            let mut count = 0;
            for key in &args[1..] {
                if db.map.contains_key(key) {
                    count += 1;
                }
            }
            format!(":{}\r\n", count).into_bytes()
        }
        "LPUSH" | "RPUSH" => {
            if args.len() < 3 {
                return format!("-ERR wrong number of arguments for '{}'", cmd.to_lowercase()).into_bytes();
            }
            let key = &args[1];
            let mut db = db_mutex.lock().await;
            
            let list = match db.map.entry(key.clone()).or_insert_with(|| RedisValue::List(std::collections::VecDeque::new())) {
                RedisValue::List(l) => l,
                RedisValue::String(_) => return "-WRONGTYPE Operation against a key holding the wrong kind of value\r\n".into(),
            };

            for val in &args[2..] {
                if cmd == "LPUSH" {
                    list.push_front(val.clone());
                } else {
                    list.push_back(val.clone());
                }
            }
            let len = list.len();
            drop(db);
            state.notifier.notify_waiters();
            format!(":{}\r\n", len).into_bytes()
        }
        "BLPOP" | "BRPOP" => {
            if args.len() < 3 {
                return format!("-ERR wrong number of arguments for '{}'", cmd.to_lowercase()).into_bytes();
            }
            let timeout_sec: f64 = match args.last().unwrap().parse() {
                Ok(t) => t,
                Err(_) => return "-ERR timeout is not a float or out of range\r\n".into(),
            };
            let keys = &args[1..args.len() - 1];
            let deadline = tokio::time::Instant::now() + Duration::from_secs_f64(timeout_sec);
            let is_blpop = cmd == "BLPOP";

            loop {
                {
                    let mut db = db_mutex.lock().await;
                    for key in keys {
                        if let Some(RedisValue::List(list)) = db.map.get_mut(*&key) {
                            if !list.is_empty() {
                                let val = if is_blpop {
                                    list.pop_front().unwrap()
                                } else {
                                    list.pop_back().unwrap()
                                };
                                return format!("*2\r\n${}\r\n{}\r\n${}\r\n{}\r\n", key.len(), key, val.len(), val).into_bytes();
                            }
                        }
                    }
                }

                if timeout_sec == 0.0 {
                    state.notifier.notified().await;
                } else {
                    let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
                    if remaining.is_zero() {
                        return "*-1\r\n".into();
                    }
                    tokio::select! {
                        _ = state.notifier.notified() => {}
                        _ = tokio::time::sleep(remaining) => {
                            return "*-1\r\n".into();
                        }
                    }
                }
            }
        }
        _ => format!("-ERR unknown command '{}'\r\n", args[0]).into_bytes(),
    }
}