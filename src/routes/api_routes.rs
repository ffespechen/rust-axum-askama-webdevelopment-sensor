use crate::handlers::sensor_api;
use crate::state::SharedState;
use axum::{
    routing::{get, post},
    Router,
};

pub fn router(state: SharedState) -> Router {
    Router::new()
        .route("/api/lecturas", post(sensor_api::registrar_lectura)) // Ruta para registrar lecturas
        .route("/api/lecturas", get(sensor_api::obtener_lecturas)) // Ruta para obtener lecturas
        .with_state(state) // Pasar el estado compartido a las rutas
}
