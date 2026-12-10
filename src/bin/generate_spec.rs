use poem_openapi::{OpenApiService};
use std::sync::{Arc, Mutex};

use sabratha::api::Api;
use sabratha::db::Db;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    // start the http server
    let port = 8000;
    let local_address = format!("http://localhost:{port}");
    println!("Sabratha: {local_address}");

    let db = Arc::new(Mutex::new(Db::in_memory()));
    let api_service =
        OpenApiService::new(Api::new(db), "Sabratha", "1.0").server(local_address);
    std::fs::write("openapi.json", api_service.spec())
}
