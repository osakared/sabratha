use std::sync::Arc;

use futures_util::lock::Mutex;
use slab::Slab;
use uuid::Uuid;

#[derive(PartialEq, Debug, Clone, Copy, Eq)]
pub enum ConnectionStatus {
    Disconnected,
    Connected,
    Idle,
    Connecting,
}

#[derive(Clone)]
pub struct Connection {
    status: ConnectionStatus,
    id: Uuid,
}

impl Connection {
    pub fn new() -> Self {
        Self {
            status: ConnectionStatus::Disconnected,
            id: Uuid::new_v4(),
        }
    }
}

pub type Storage = Arc<Mutex<Slab<Connection>>>;

#[cfg(test)]
mod tests {
    use super::{Connection, ConnectionStatus};

    #[test]
    fn connection_fails() {
        let connection = Connection::new();
        assert_eq!(connection.status, ConnectionStatus::Disconnected);
    }
}
