use axum::{extract::Path, http::StatusCode, Json};
use crate::state::{AddVechicle,Vechicle};
use uuid::Uuid;

pub async fn get_handle() -> String {
    return "Hello world".to_string();
}

pub async fn get_handler_path(Path(name): Path<String>) -> String {
  format!("Welcome {}.",name)
}

pub async fn create_vehicle(Json(payload): Json<AddVechicle>) -> (StatusCode,Json<Vechicle>) {
  let vehicle_id = Uuid::new_v4();
  let vehicle = Vechicle {
    vehicle_id,
    vehicle_name: payload.vehicle_name,
    vehicle_model: payload.vehicle_model,
    vechicle_price: payload.vechicle_price
  };
  (StatusCode::CREATED,axum::Json(vehicle))
} 

