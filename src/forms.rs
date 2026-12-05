use poem::connect;
use poem_openapi::{Object};
use rusqlite::{Connection, Result, Row};
use uuid::Uuid;

use crate::model::Model;

// /// Represents the type of a `FormField` which determines the underlying data type in saved `FormResponse`s
// #[derive(serde::Serialize, serde::Deserialize, Copy, Clone, Eq, PartialEq, Debug)]
// pub enum FormFieldType {
//     Text,
//     Number,
//     CheckboxBoolean,
//     CheckboxMultiple,
//     Radio,
//     Select,
//     Signature,
//     ImageFile,
// }

// impl Default for FormFieldType {
//     fn default() -> Self {
//         Self::Text
//     }
// }

// /// Row backing a form field
// #[derive(Clone, serde::Serialize)]
// pub struct FormField {
//     pub id: Uuid,
//     pub form_id: String,
//     pub label: String,
//     pub help: String,
//     pub input_type: FormFieldType,
//     pub option_values: Vec<String>,
// }

// impl Default for FormField {
//     fn default() -> Self {
//         Self {
//             id: Uuid::new_v4(),
//             form_id: String::default(),
//             label: String::default(),
//             help: String::default(),
//             input_type: FormFieldType::default(),
//             option_values: vec![],
//         }
//     }
// }

// impl FormField {
//     /// Creates a `FormField` with given parent form, inserts into db and returns result or error
//     pub fn create(form_id: &String) -> Result<Self, turbosql::Error> {
//         let mut row = Self::default();
//         row.form_id = form_id.clone();
//         match row.insert() {
//             Ok(id) => select!(FormField "WHERE rowid = " id),
//             Err(e) => Err(e),
//         }
//     }

//     /// Tries to find a single `FormField` with given id
//     pub fn find(id: &String) -> Result<Self, turbosql::Error> {
//         select!(FormField "WHERE id = " id)
//     }
// }

/// Row backing a form (SQLite storage only)
#[derive(Clone, Object)]
pub struct Form {
    #[oai(read_only)]
    pub id: Uuid,
    pub title: String,
}

impl Form {
    fn from_row(row: &Row<'_>) -> Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?                
        })
    }
}

impl Model for Form {
    fn setup(connection: &Connection) -> Result<()> {
        connection.execute(
            "CREATE TABLE forms (
                id   BLOB PRIMARY KEY,
                title TEXT NOT NULL
            )",(),
        )?;
        Ok(())
    }

    fn insert(&self, connection: &Connection) -> Result<Self> {
        connection.execute("INSERT INTO forms (id, title) VALUES (?1, ?2)",
            (Uuid::new_v4().as_bytes(), &self.title))?;
        let rowid = connection.last_insert_rowid();
        let mut statement = connection.prepare("SELECT id, title from forms where rowid = ?1")?;
        statement.query_one([rowid], |row| Self::from_row(row))
    }

    fn update(&self, input: &Self, connection: &Connection) -> Result<Self> {
        connection.execute("UPDATE forms SET title = ?1 WHERE id = ?2",
            (&input.title, &self.id))?;
        Self::find(&self.id, connection)
    }

    fn select(connection: &Connection) -> Result<Vec<Self>> {
        let mut statement = connection.prepare("SELECT id, title from forms")?;
        let iter = statement.query_map([], |row| Self::from_row(row))?;
        iter.collect()
    }

    fn find(id: &Uuid, connection: &Connection) -> Result<Self> {
        let mut statement = connection.prepare("SELECT id, title from forms where id = ?1")?;
        statement.query_one([id], |row| Self::from_row(row))
    }
}

// #[cfg(test)]
// mod tests {
//     use super::{FormField, FormFieldType, Form};

//     #[test]
//     fn create_form() {
//         let form = Form::create().unwrap();
//         assert!(!form.id.is_empty());
//         assert_eq!(form.title, "");
//     }

//     #[test]
//     fn find_form() {
//         let form = Form::create().unwrap();
//         let found = Form::find(&form.id).unwrap();
//         assert_eq!(found.id, form.id);
//     }

//     #[test]
//     fn query_forms() {
//         let before = Form::query().len();
//         Form::create().unwrap();
//         Form::create().unwrap();
//         let after = Form::query().len();
//         assert_eq!(after - before, 2);
//     }

//     #[test]
//     fn create_form_field() {
//         let form = Form::create().unwrap();
//         let field = FormField::create(&form.id).unwrap();
//         assert!(!field.id.is_empty());
//         assert_eq!(field.form_id, form.id);
//         assert_eq!(field.input_type, FormFieldType::Text);
//     }

//     #[test]
//     fn find_form_field() {
//         let form = Form::create().unwrap();
//         let field = FormField::create(&form.id).unwrap();
//         let found = FormField::find(&field.id).unwrap();
//         assert_eq!(found.id, field.id);
//         assert_eq!(found.form_id, form.id);
//     }

//     #[test]
//     fn form_has_fields() {
//         let form = Form::create().unwrap();
//         assert_eq!(form.form_fields().len(), 0);

//         FormField::create(&form.id).unwrap();
//         FormField::create(&form.id).unwrap();
//         assert_eq!(form.form_fields().len(), 2);
//     }
// }
