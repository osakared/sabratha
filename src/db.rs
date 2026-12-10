use rusqlite::Connection;

use crate::forms::{Form, FormField};
use crate::model::Model;

pub struct Db {
    pub connection: Connection,
}

impl Db {
    pub fn new() -> Self {
        // Should abort because we need a db to do anything!
        let connection = Connection::open_in_memory().expect("Failed to open database somehow!");
        Form::setup(&connection).expect("Failed to create Form table");
        FormField::setup(&connection).expect("Failed to create FormField table");

        Self { connection }
    }

    /// For testing and stubbing
    pub fn in_memory() -> Self {
        // Obviously, change this once new() defaults to a local file
        Self::new()
    }
}