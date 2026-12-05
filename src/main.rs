use poem::{listener::TcpListener, Route};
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

    let db = Arc::new(Mutex::new(Db::new()));
    let api_service =
        OpenApiService::new(Api::new(db), "Hello World", "1.0").server(local_address);
    let ui = api_service.swagger_ui();
    let app = Route::new().nest("/", api_service).nest("/docs", ui);

    poem::Server::new(TcpListener::bind(format!("0.0.0.0:{port}")))
        .run(app)
        .await
}
