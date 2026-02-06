use crate::models::sensor::Lectura;
use crate::state::SharedState;
use askama::Template;
use axum::{extract::State, response::Html};
use futures_util::TryStreamExt; // Para manejar el cursor de mongodb
use mongodb::bson::doc;

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    lecturas: Vec<Lectura>,
}

pub async fn mostrar_dashboard(State(state): State<SharedState>) -> impl axum::response::IntoResponse {
    let collection = crate::db::obtener_coleccion_lecturas(&state.db);

    // Obtener las últimas 10 lecturas
    let filter = doc! {}; // Sin filtro para obtener todas las lecturas
    let limite = 10; // Limitar a las últimas 10 lecturas

    let mut cursor = collection
        .find(filter)
        .sort(mongodb::bson::doc! { "timestamp": -1 }) // Ordenar por fecha descendente
        .limit(limite) // Limitar a las últimas 10 lecturas
        .await
        .unwrap();
    let mut lecturas = Vec::new();

    while let Some(lectura) = cursor.try_next().await.unwrap() {
        lecturas.push(lectura);
    }

    Html(DashboardTemplate { lecturas }.render().unwrap())
}
