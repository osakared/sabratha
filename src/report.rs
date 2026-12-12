use poem_openapi::{Enum, Object};
use rusqlite::{Connection, Error, Result, Row, types::{FromSql, ToSql, Assign}};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::Model;

pub struct FilledField {
    pub form_field_id: Uuid,
    /// Essentially a cache of the field's title in case the original field changes or is removed
    pub form_field_title: String,
    pub value: String
}


#[derive(Clone, Object)]
pub struct ReportTemplate {
    #[oai(read_only)]
    pub id: Uuid,
    pub title: String,
    pub logo: String,
    pub forms: Vec<Uuid>
}