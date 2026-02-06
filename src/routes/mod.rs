use crate::state::SharedState;
use axum::Router;

mod api_routes; // Archivo src/routes/api_routes.rs
mod html_routes; // Archivo src/routes/html_routes.rs

pub fn crear_router(state: SharedState) -> Router {
    Router::new()
        .merge(api_routes::router(state.clone())) // Rutas para la API
        .merge(html_routes::router(state)) // Rutas para el dashboard HTML
}
