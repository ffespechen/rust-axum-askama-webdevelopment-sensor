use mongodb::Database;
// Para compartir el estado de la aplicación (como la conexión a la base de datos)
// Atomic Reference Counting
use std::sync::Arc;

pub struct AppState {
    pub db: Database,
}

// Definimos un alias para que sea más fácil de escribir en los handlers
pub type SharedState = Arc<AppState>;
