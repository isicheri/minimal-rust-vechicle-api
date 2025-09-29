use serde::{Deserialize,Serialize};
use uuid::Uuid;


#[derive(Serialize)]
pub struct Vechicle {
  pub vehicle_id: Uuid,
  pub vehicle_name: String,
  pub vehicle_model: String,
  pub vechicle_price: f32,
}

#[derive(Deserialize)]
pub struct AddVechicle {
  pub vehicle_name: String,
  pub vehicle_model: String,
  pub vechicle_price: f32,
}
