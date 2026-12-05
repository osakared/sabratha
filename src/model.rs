use rusqlite::{Connection, Result};
use uuid::Uuid;

pub trait Model : Sized {
    fn setup(connection: &Connection) -> Result<()>;
    fn insert(&self, connection: &Connection) -> Result<Self>;
    fn update(&self, input: &Self, connection: &Connection) -> Result<Self>;
    fn select(connection: &Connection) -> Result<Vec<Self>>;
    fn find(id: &Uuid, connection: &Connection) -> Result<Self>;
}