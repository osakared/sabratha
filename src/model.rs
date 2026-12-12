use rusqlite::{Connection, Result, Row};
use uuid::Uuid;

fn find<T: Model + ?Sized>(id: &Uuid, connection: &Connection) -> Result<T> {
    let sql = format!("SELECT {} FROM {} WHERE id = ?1", T::COLUMNS, T::TABLE);
    connection.prepare_cached(&sql)?.query_one([id], T::from_row)
}

pub fn remove<T: Model + ?Sized>(id: &Uuid, connection: &Connection) -> Result<()> {
    let sql = format!("DELETE from {} WHERE id = ?1", T::TABLE);
    let affected = connection.prepare_cached(&sql)?.execute([id])?;
    if affected == 0 { return Err(rusqlite::Error::QueryReturnedNoRows); }
    Ok(())
}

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
        find(id, connection)
    }

    fn remove(id: &Uuid, connection: &Connection) -> Result<()> {
        remove::<Self>(id, connection)
    }
}