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
    async fn index(&self) -> Response<()> {
        Ok(())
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

    #[oai(path = "/form/:id", method = "get")]
    async fn get_form(&self, id: Path<String>) -> Response<Json<Form>> {
        let db = self.db.lock()?;
        let uuid = Uuid::try_parse(&id.0)?;
        let form = Form::find(&uuid, &db.connection)?;
        Ok(Json(form))
    }

    #[oai(path = "/form/:id", method = "delete")]
    async fn delete_form(&self, id: Path<String>) -> Response<()> {
        let db = self.db.lock()?;
        let form_id = Uuid::try_parse(&id.0)?;
        Form::remove(&form_id, &db.connection)?;
        Ok(())
    }

    #[oai(path = "/form/:id", method = "put")]
    async fn update_form(&self, id: Path<String>, input: Json<Form>) -> Response<Json<Form>> {
        let db = self.db.lock()?;
        let uuid = Uuid::try_parse(&id.0)?;
        let form = Form::find(&uuid, &db.connection)?;
        let form = form.update(&input.0, &db.connection)?;
        Ok(Json(form))
    }

    #[oai(path = "/form/:id/fields", method = "get")]
    async fn form_fields(&self, id: Path<String>) -> Response<Json<Vec<FormField>>> {
        let db = self.db.lock()?;
        let form_id = Uuid::try_parse(&id.0)?;
        let form_fields = FormField::select_for_parent(form_id, &db.connection)?;
        Ok(Json(form_fields))
    }

    #[oai(path = "/form/:id/fields", method = "post")]
    async fn create_form_field(&self, id: Path<String>, input: Json<FormField>) -> Response<Json<FormField>> {
        let db = self.db.lock()?;
        let form_id = Uuid::try_parse(&id.0)?;
        let form = Form::find(&form_id, &db.connection)?;
        let form_field = form.insert_form_field(&input.0, &db.connection)?;
        Ok(Json(form_field))
    }

    #[oai(path = "/form/:id/field/:field_id", method = "get")]
    async fn get_form_field(&self, _id: Path<String>, field_id: Path<String>) -> Response<Json<FormField>> {
        let db = self.db.lock()?;
        let form_field_id = Uuid::try_parse(&field_id.0)?;
        let form_field = FormField::find(&form_field_id, &db.connection)?;
        Ok(Json(form_field))
    }

    #[oai(path = "/form/:id/field/:field_id", method = "delete")]
    async fn delete_form_field(&self, _id: Path<String>, field_id: Path<String>) -> Response<()> {
        let db = self.db.lock()?;
        let form_field_id = Uuid::try_parse(&field_id.0)?;
        FormField::remove(&form_field_id, &db.connection)?;
        Ok(())
    }

    #[oai(path = "/form/:id/field/:field_id", method = "put")]
    async fn update_form_field(&self, _id: Path<String>, field_id: Path<String>, input: Json<FormField>) -> Response<Json<FormField>> {
        let db = self.db.lock()?;
        let form_field_id = Uuid::try_parse(&field_id.0)?;
        let form_field = FormField::find(&form_field_id, &db.connection)?;
        let form_field = form_field.update(&input.0, &db.connection)?;
        Ok(Json(form_field))
    }
}