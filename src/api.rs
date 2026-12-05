use poem::{Error, Result, http::StatusCode};
use poem_openapi::{OpenApi, payload::Json, param::{Path, Query}, payload::PlainText};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use crate::db::Db;
use crate::forms::{Form, FormField};
use crate::model::Model;

pub struct Api {
    db: Arc<Mutex<Db>>,
}

impl Api {
    pub fn new(db: Arc<Mutex<Db>>) -> Self {
        Self { db }
    }

    fn err_to_status<E: std::fmt::Display>(e: E) -> Error {
        Error::from_string(e.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
    }
}

#[OpenApi]
impl Api {
    #[oai(path = "/", method = "get")]
    async fn index(&self, name: Query<Option<String>>) -> PlainText<String> {
        match name.0 {
            Some(name) => PlainText(format!("OK, {}!", name)),
            None => PlainText("hello!".to_string()),
        }
    }

    #[oai(path = "/forms", method = "get")]
    async fn forms(&self) -> Result<Json<Vec<Form>>> {
        let db = self.db.lock().map_err(Self::err_to_status)?;
        let forms = Form::select(&db.connection).map_err(Self::err_to_status)?;
        Ok(Json(forms))
    }

    #[oai(path = "/forms", method = "post")]
    async fn create_form(&self, form: Json<Form>) -> Result<Json<Form>> {
        let db = self.db.lock().map_err(Self::err_to_status)?;
        let form = form.0.insert(&db.connection).map_err(Self::err_to_status)?;
        Ok(Json(form))
    }

    #[oai(path = "/forms/:id", method = "get")]
    async fn get_form(&self, id: Path<String>) -> Result<Json<Form>> {
        let db = self.db.lock().map_err(Self::err_to_status)?;
        let uuid = Uuid::try_parse(&id.0).map_err(Self::err_to_status)?;
        let form = Form::find(&uuid, &db.connection).map_err(Self::err_to_status)?;
        Ok(Json(form))
    }

    #[oai(path = "/forms/:id", method = "put")]
    async fn update_form(&self, id: Path<String>, input: Json<Form>) -> Result<Json<Form>> {
        let db = self.db.lock().map_err(Self::err_to_status)?;
        let uuid = Uuid::try_parse(&id.0).map_err(Self::err_to_status)?;
        let form = Form::find(&uuid, &db.connection).map_err(Self::err_to_status)?;
        form.update(&input.0, &db.connection).map_err(Self::err_to_status)?;
        Ok(Json(form))
    }

    #[oai(path = "/forms/:id/fields", method = "get")]
    async fn get_form_fields(&self, id: Path<String>) -> Result<Json<Vec<FormField>>> {
        let db = self.db.lock().map_err(Self::err_to_status)?;
        let form_id = Uuid::try_parse(&id.0).map_err(Self::err_to_status)?;
        let form_fields = FormField::select_for_parent(form_id, &db.connection).map_err(Self::err_to_status)?;
        Ok(Json(form_fields))
    }
}