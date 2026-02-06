use crate::db;
use crate::models::sensor::Lectura;
use crate::state::SharedState;
use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use futures_util::TryStreamExt;
use mongodb::bson::doc;

pub async fn registrar_lectura(
    State(state): State<SharedState>,
    Json(mut payload): Json<Lectura>,
) -> Result<StatusCode, StatusCode> {

    // -- Lógica de corrección de fechas
    let ahora = Utc::now();

    if payload.timestamp > ahora || payload.timestamp.timestamp() < 946684800 { // Año 2000 en timestamp
        payload.timestamp = ahora;
    }

    let collection = db::obtener_coleccion_lecturas(&state.db);

    collection
        .insert_one(payload)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(StatusCode::CREATED)
}

pub async fn obtener_lecturas(
    State(state): State<SharedState>,
) -> Result<Json<Vec<Lectura>>, StatusCode> {
    let collection = db::obtener_coleccion_lecturas(&state.db);

    let mut cursor = collection
        .find(doc! {})
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut lecturas = Vec::new();
    while let Some(lectura) = cursor.try_next().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? {
        lecturas.push(lectura);
    }

    Ok(Json(lecturas))
}