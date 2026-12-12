use poem_openapi::{Enum, Object};
use rusqlite::{Connection, Error, Result, Row, types::{FromSql, ToSql, Assign}};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::Model;


pub struct FilledField {
    pub form_field_id: Uuid,
    /// Essentially a cache of the field's title in case the original field changes or is removed
    pub form_field_title: String,
    /// Arbitrary data. Unsure how/where/if to enforce that this conforms to the type in associated FormField
    pub value: String
}

/// A report, filled out with user data and optionally tables from dataloggers
/// This should be thought of as a "print" that doesn't retroactively update from the `ReportTemplate`
/// e.g., reopening one won't automatically replace a calibration machine serial number with a new
/// hard-coded default. Should also handle changed and removed fields
#[derive(Clone, Object)]
pub struct Report {
    #[oai(read_only)]
    pub id: Uuid,
    #[oai(read_only)]
    pub report_template_id: Uuid,
}


#[derive(Clone, Object)]
pub struct ReportTemplate {
    #[oai(read_only)]
    pub id: Uuid,
    /// name fields should be constrained to slug format or at least alphanumeric, no spaces
    /// It won't become variable names but just think naming conventions for a name field in a form
    pub name: String,
    pub title: String,
    /// This will be up to UX design, but it makes sense to have one default form generated in the report-making
    /// process to transparently facilitate easily attaching default documents (e.g., logo, calibration documents
    /// for the datalogger itself)
    pub forms: Vec<Uuid>,
    /// This should be lua code, so that users don't need to learn multiple languages (programmers don't even
    /// understand TeX and typst) and so we could swap underlying engine without creating any incompatibilities.
    /// This should start with a good default - logo, forms in order, tables, attachments and have editing
    /// this as an advanced feature
    pub presentation: String,
}