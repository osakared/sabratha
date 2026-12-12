use poem_openapi::{Enum, Object};
use rusqlite::{Connection, Error, Result, Row, types::{FromSql, ToSql, Assign}};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::Model;

/// Represents the type of a `FormField` which determines the underlying data type in saved `FormResponse`s
#[derive(Clone, Enum, Deserialize, Serialize)]
pub enum FormFieldType {
    Text,
    Number,
    Email,
    CheckboxBoolean,
    CheckboxMultiple,
    Radio,
    Select,
    /// Image data that represents a signature
    Signature,
    ImageFile,
    /// Allows lua code that can reference other fields, tables, etc.
    Code,
    /// Reference to a table
    TableRef,
    /// Reference to a file or blob of data that can be printed (pdf, html, image formats)
    FileRef,
}

/// More free-form data for `FormField`
/// We will need to facilitate migrations between versions of this
/// if we keep it free-form
#[derive(Clone, Object, Deserialize, Serialize)]
pub struct FormFieldData {
    pub label: String,
    /// analogous to name in html forms, can by used for scripts
    pub name: String,
    pub help: String,
    pub input_type: FormFieldType,
    pub option_values: Vec<String>,
}

impl FromSql for FormFieldData {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let res:  Self = serde_json::from_str(value.as_str()?).map_err(|_| {
            rusqlite::types::FromSqlError::InvalidType
        })?;
        Ok(res)
    }
}

impl ToSql for FormFieldData {
    fn to_sql(&self, a: Assign<'_>) -> Result<()> {
        let res = serde_json::to_string(&self).map_err(|e| {
            Error::ToSqlConversionFailure(e.to_string().into())
        })?;
        a.assign_transient_text(res)
    }
}

/// A single field on a form
#[derive(Clone, Object)]
pub struct FormField {
    #[oai(read_only)]
    pub id: Uuid,
    #[oai(read_only)]
    pub form_id: Uuid,
    pub sort_order: i32,
    pub data: FormFieldData,
}

impl FormField {
    pub fn select_for_parent(form_id: Uuid, connection: &Connection) -> Result<Vec<Self>> {
        let sql = format!("SELECT {} FROM {} WHERE form_id = ?1", Self::COLUMNS, Self::TABLE);
        let mut statement = connection.prepare_cached(&sql)?;
        statement.query_map([form_id], Self::from_row)?.collect()
    }
}

impl Model for FormField {
    const TABLE: &'static str = "form_fields";
    const COLUMNS: &'static str = "id, form_id, sort_order, data";

    fn from_row(row: &Row<'_>) -> Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            form_id: row.get(1)?,
            sort_order: row.get(2)?,
            data: row.get(3)?,
        })
    }

    fn setup(connection: &Connection) -> Result<()> {
        connection.execute(
            "CREATE TABLE form_fields (
                id   BLOB PRIMARY KEY,
                form_id BLOB NOT NULL,
                sort_order INTEGER NOT NULL,
                data STRING
            )",(),
        )?;
        Ok(())
    }

    fn insert(&self, connection: &Connection) -> Result<Self> {
        connection.query_row(
            "INSERT INTO form_fields (id, form_id, data) VALUES (?1, ?2, ?3) RETURNING id, form_id, data",
            (Uuid::new_v4(), &self.form_id, &self.data),
            Self::from_row,
        )
    }

    fn update(&self, input: &Self, connection: &Connection) -> Result<Self> {
        connection.query_row(
            "UPDATE form_fields SET data = ?1 WHERE id = ?2 RETURNING id, form_id, data",
            (&input.data, &self.id),
            Self::from_row,
        )
    }

    fn remove(id: &Uuid, connection: &Connection) -> Result<()> {
        let sql = format!("DELETE from {} WHERE form_id = ?1", FormField::TABLE);
        connection.prepare_cached(&sql)?.execute([id])?;
        crate::model::remove::<Self>(&id, &connection)?;
        Ok(())
    }
}

/// Represents a custom form
#[derive(Clone, Object)]
pub struct Form {
    #[oai(read_only)]
    pub id: Uuid,
    pub title: String,
}

impl Form {
    pub fn insert_form_field(&self, form_field: &FormField, connection: &Connection) -> Result<FormField> {
        let child_form_field = FormField {
            form_id: self.id,
            ..form_field.clone()
        };
        child_form_field.insert(&connection)
    }
}

impl Model for Form {
    const TABLE: &'static str = "forms";
    const COLUMNS: &'static str = "id, title";

    fn from_row(row: &Row<'_>) -> Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?,
        })
    }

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
        connection.query_row(
            "INSERT INTO forms (id, title) VALUES (?1, ?2) RETURNING id, title",
            (Uuid::new_v4(), &self.title),
            Self::from_row,
        )
    }

    fn update(&self, input: &Self, connection: &Connection) -> Result<Self> {
        connection.query_row(
            "UPDATE forms SET title = ?1 WHERE id = ?2 RETURNING id, title",
            (&input.title, &self.id),
            Self::from_row,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Form;
    use crate::db::Db;
    use crate::model::Model;
    use uuid::Uuid;

    fn new_form() -> Form {
        Form {
            title: "Test Form".to_owned(),
            id: Uuid::new_v4()
        }
    }

    #[test]
    fn create_form() {
        let db = Db::in_memory();
        let form = Form {
            title: "Test Form".to_owned(),
            id: Uuid::nil()
        };
        assert!(form.id.is_nil());
        let form = form.insert(&db.connection).unwrap();
        assert!(!form.id.is_nil());
        assert_eq!(form.title, "Test Form");
    }

    #[test]
    fn find_form() {
        let db = Db::in_memory();
        let form = new_form();
        let form = form.insert(&db.connection).unwrap();
        let found = Form::find(&form.id, &db.connection).unwrap();
        assert_eq!(found.id, form.id);
        let res = Form::find(&Uuid::new_v4(), &db.connection);
        assert!(res.is_err());
    }

    #[test]
    fn query_forms() {
        let db = Db::in_memory();
        let before = Form::select(&db.connection).unwrap().len();
        for _ in 0..2 {
            let form = new_form();
            form.insert(&db.connection).expect("didn't successfully save");
        }
        let after = Form::select(&db.connection).unwrap().len();
        assert_eq!(after - before, 2);
    }

    #[test]
    fn delete_form() {
        let db = Db::in_memory();
        let form = new_form();
        let form = form.insert(&db.connection).expect("Failed to insert");
        Form::remove(&form.id, &db.connection).expect("Couldn't remove");
        let after = Form::select(&db.connection).unwrap().len();
        assert_eq!(after, 0);
        // Ensure double-delete fails
        let res = Form::remove(&form.id, &db.connection);
        assert_eq!(res, Err(rusqlite::Error::QueryReturnedNoRows));
    }

    // #[test]
    // fn create_form_field() {
    //     let form = Form::create().unwrap();
    //     let field = FormField::create(&form.id).unwrap();
    //     assert!(!field.id.is_empty());
    //     assert_eq!(field.form_id, form.id);
    //     assert_eq!(field.input_type, FormFieldType::Text);
    // }

    // #[test]
    // fn find_form_field() {
    //     let form = Form::create().unwrap();
    //     let field = FormField::create(&form.id).unwrap();
    //     let found = FormField::find(&field.id).unwrap();
    //     assert_eq!(found.id, field.id);
    //     assert_eq!(found.form_id, form.id);
    // }

    // #[test]
    // fn form_has_fields() {
    //     let form = Form::create().unwrap();
    //     assert_eq!(form.form_fields().len(), 0);

    //     FormField::create(&form.id).unwrap();
    //     FormField::create(&form.id).unwrap();
    //     assert_eq!(form.form_fields().len(), 2);
    // }
}
