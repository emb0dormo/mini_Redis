use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::{Mutex, Notify};

#[derive(Clone, Debug)]
pub enum RedisValue {
    String(String),
    List(VecDeque<String>),
}

pub struct Database {
    pub map: HashMap<String, RedisValue>,
}

pub struct SharedState {
    pub dbs: Vec<Mutex<Database>>,
    pub notifier: Arc<Notify>,
}

impl SharedState {
    pub fn new() -> Self {
        let mut dbs = Vec::with_capacity(16);
        for _ in 0..16 {
            dbs.push(Mutex::new(Database {
                map: HashMap::new(),
            }));
        }
        Self {
            dbs,
            notifier: Arc::new(Notify::new()),
        }
    }
}