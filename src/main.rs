use axum::{routing::{get, post}, Router};

mod handlers;
pub mod state;
use crate::handlers::{create_vehicle, get_all_vehicle, get_vehicle_by_id};


#[tokio::main(flavor = "current_thread")]
async fn main() {
let app = Router::new()
    .route("/app", get(handlers::get_handle))
    .route("/app/{name}", get(handlers::get_handler_path))
    .route("/app/vehicle", post(create_vehicle))
    .route("/app/vehicle", get(get_all_vehicle))
    .route("/app/vehicle/{vehicle_id}",get(get_vehicle_by_id));
let addresss = "0.0.0.0:8000";
let listener =  tokio::net::TcpListener::bind(addresss).await.unwrap();
axum::serve(listener,app).await.unwrap();
}