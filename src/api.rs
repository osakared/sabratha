use poem_openapi::{OpenApi, payload::Json, param::{Path, Query}, payload::PlainText};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use crate::db::Db;
use crate::forms::{Form, FormField};
use crate::model::Model;
use crate::response::Response;

pub struct Api {
    db: Arc<Mutex<Db>>,
}

impl Api {
    pub fn new(db: Arc<Mutex<Db>>) -> Self {
        Self { db }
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
    async fn forms(&self) -> Response<Json<Vec<Form>>> {
        let db = self.db.lock()?;
        let forms = Form::select(&db.connection)?;
        Ok(Json(forms))
    }

    #[oai(path = "/forms", method = "post")]
    async fn create_form(&self, form: Json<Form>) -> Response<Json<Form>> {
        let db = self.db.lock()?;
        let form = form.0.insert(&db.connection)?;
        Ok(Json(form))
    }

    #[oai(path = "/forms/:id", method = "get")]
    async fn get_form(&self, id: Path<String>) -> Response<Json<Form>> {
        let db = self.db.lock()?;
        let uuid = Uuid::try_parse(&id.0)?;
        let form = Form::find(&uuid, &db.connection)?;
        Ok(Json(form))
    }

    #[oai(path = "/forms/:id", method = "put")]
    async fn update_form(&self, id: Path<String>, input: Json<Form>) -> Response<Json<Form>> {
        let db = self.db.lock()?;
        let uuid = Uuid::try_parse(&id.0)?;
        let form = Form::find(&uuid, &db.connection)?;
        form.update(&input.0, &db.connection)?;
        Ok(Json(form))
    }

    #[oai(path = "/forms/:id/fields", method = "get")]
    async fn get_form_fields(&self, id: Path<String>) -> Response<Json<Vec<FormField>>> {
        let db = self.db.lock()?;
        let form_id = Uuid::try_parse(&id.0)?;
        let form_fields = FormField::select_for_parent(form_id, &db.connection)?;
        Ok(Json(form_fields))
    }
}