use axum::{routing::{get, post}, Router};

use crate::handlers::{create_vehicle, get_all_vehicle};
mod handlers;
pub mod state;

#[tokio::main(flavor = "current_thread")]
async fn main() {
let app = Router::new()
    .route("/app", get(handlers::get_handle))
    .route("/app/{name}", get(handlers::get_handler_path))
    .route("/app/vehicle", post(create_vehicle))
    .route("/app/vehicle", get(get_all_vehicle));
let addresss = "0.0.0.0:8000";
let listener =  tokio::net::TcpListener::bind(addresss).await.unwrap();
axum::serve(listener,app).await.unwrap();
}