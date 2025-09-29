use std::str::FromStr;

use axum::{extract::{Path}, http::StatusCode, Json};
use serde_json::{json, Value};
use crate::state::{AddVechicle,Vechicle,VEHICLE_ARRAY};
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

pub async fn get_all_vehicle() -> (StatusCode,Json<Value>) {

  let vehicles = json!([
        {
            "vehicle_id": "fbf00ad9-d391-492a-8093-9cb621cddf6d",
            "vehicle_name": "Camry",
            "vehicle_model": "2012",
            "vehicle_price": 0.0
        },
        {
            "vehicle_id": "fe366234-9090-401f-b581-d20d5fd1f344",
            "vehicle_name": "Benz",
            "vehicle_model": "2013",
            "vehicle_price": 0.0
        },
        {
            "vehicle_id": "7b91fe3d-7217-4d54-a1d7-b0d5d4591ebb",
            "vehicle_name": "Lexus",
            "vehicle_model": "2017",
            "vehicle_price": 1000.0
        },
        {
            "vehicle_id": "7b91fe3d-7217-4d54-a1d7-bekied4591ebb",
            "vehicle_name": "Lexus",
            "vehicle_model": "2018",
            "vehicle_price": 1040.0
        },
        {
            "vehicle_id": "7b91fe3d-7217-4d54-a1d7-b0d5d4591ebb",
            "vehicle_name": "Lexus",
            "vehicle_model": "2090",
            "vehicle_price": 1000.0
        }
    ]);
    (StatusCode::OK, Json(vehicles))
}



#[axum::debug_handler]
pub async fn get_vehicle_by_id(Path(vehicle_id): Path<String>) -> (StatusCode,Json<Value>) {
    let &(x,y,z,q) = VEHICLE_ARRAY.iter().find(|x| x.0.to_owned() == vehicle_id ).unwrap();
  
   let vehicle = Vechicle {
    vehicle_id: Uuid::from_str(x).unwrap(),
    vehicle_name: y.to_string(),
    vehicle_model: z.to_string(),
    vechicle_price: q
   };
    
    (StatusCode::OK,Json(json!(vehicle)))
    
}