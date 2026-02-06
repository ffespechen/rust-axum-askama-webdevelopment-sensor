use chrono::{DateTime, Utc};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Lectura {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub sensor_id: String,
    pub magnitud: String,
    pub valor: f64,
    pub unidad: String,
    pub timestamp: DateTime<Utc>,
}
