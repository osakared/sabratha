use rusqlite::{Connection, Result, Row};
use serde_rusqlite::to_params_named;
use uuid::Uuid;

/// Represents a table in the db
pub trait Model : Sized {
    // These should be replaced with some sort of macro
    const TABLE: &'static str;
    /// the rows used in queries, e.g., "id, title"
    const COLUMNS: &'static str;

    fn from_row(row: &Row<'_>) -> Result<Self>;
    fn setup(connection: &Connection) -> Result<()>;
    fn insert(&self, connection: &Connection) -> Result<Self>;
    fn update(&self, input: &Self, connection: &Connection) -> Result<Self>;

    fn select(connection: &Connection) -> Result<Vec<Self>> {
        let sql = format!("SELECT {} FROM {}", Self::COLUMNS, Self::TABLE);
        let mut statement = connection.prepare_cached(&sql)?;
        statement.query_map([], Self::from_row)?.collect()
    }

    fn find(id: &Uuid, connection: &Connection) -> Result<Self> {
        let sql = format!("SELECT {} FROM {} WHERE id = ?1", Self::COLUMNS, Self::TABLE);
        connection.prepare_cached(&sql)?.query_one([id], Self::from_row)
    }
}