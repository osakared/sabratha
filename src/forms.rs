// use poem::Error;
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
    CheckboxBoolean,
    CheckboxMultiple,
    Radio,
    Select,
    Signature,
    ImageFile,
}

/// More free-form data for `FormField`
/// We will need to facilitate migrations between versions of this
/// if we keep it free-form
#[derive(Clone, Object, Deserialize, Serialize)]
pub struct FormFieldData {
    pub label: String,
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
    pub id: Uuid,
    pub form_id: String,
    pub sort_order: i32,
    pub data: FormFieldData,
}

impl FormField {
    pub fn select_for_parent(form_id: Uuid, connection: &Connection) -> Result<Vec<Self>> {
        let sql = format!("SELECT {} FROM {} where form_id = ?1", Self::COLUMNS, Self::TABLE);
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
}

/// Row backing a form
#[derive(Clone, Object)]
pub struct Form {
    #[oai(read_only)]
    pub id: Uuid,
    pub title: String,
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
