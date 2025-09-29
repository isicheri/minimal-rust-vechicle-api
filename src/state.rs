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
pub const VEHICLE_ARRAY: &[(&str, &str, &str, f32)] = &[
    ("fbf00ad9-d391-492a-8093-9cb621cddf6d", "Camry", "2012", 0.0),
    ("fe366234-9090-401f-b581-d20d5fd1f344", "Benz", "2013", 0.0),
    ("7b91fe3d-7217-4d54-a1d7-b0d5d4591ebb", "Lexus", "2017", 1000.0),
    ("7b91fe3d-7217-4d54-a1d7-bekied4591ebb", "Lexus", "2018", 1040.0),
    ("7b91fe3d-7217-4d54-a1d7-b0d5d4591ebb", "Lexus", "2090", 1000.0),
];
