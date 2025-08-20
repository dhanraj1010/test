use axum::{response::Json, Extension, http::StatusCode, extract::Path};
use serde_json::{Value, json};
use uuid::Uuid;
use validator::Validate;

use crate::{
    models::{CreateClientRequest, UpdateClientRequest},
    database::{Database, Client},
};

pub async fn get_clients(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
) -> Result<Json<Vec<Client>>, StatusCode> {
    let clients = sqlx::query_as!(
        Client,
        "SELECT * FROM clients WHERE realm_id = $1 ORDER BY created_at DESC",
        realm_id
    )
    .fetch_all(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(clients))
}

pub async fn get_client(
    Path((realm_id, client_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Client>, StatusCode> {
    let client = sqlx::query_as!(
        Client,
        "SELECT * FROM clients WHERE realm_id = $1 AND id = $2",
        realm_id,
        client_id
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(client))
}

pub async fn create_client(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
    Json(request): Json<CreateClientRequest>,
) -> Result<Json<Client>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Generate client secret
    let client_secret = uuid::Uuid::new_v4().to_string();

    let client = sqlx::query_as!(
        Client,
        "INSERT INTO clients (realm_id, client_id, client_secret, name, description, redirect_uris) 
         VALUES ($1, $2, $3, $4, $5, $6) 
         RETURNING *",
        realm_id,
        request.client_id,
        client_secret,
        request.name,
        request.description,
        &request.redirect_uris
    )
    .fetch_one(database.pool())
    .await
    .map_err(|e| {
        if e.to_string().contains("duplicate key") {
            StatusCode::CONFLICT
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    })?;

    Ok(Json(client))
}

pub async fn update_client(
    Path((realm_id, client_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
    Json(request): Json<UpdateClientRequest>,
) -> Result<Json<Client>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let client = sqlx::query_as!(
        Client,
        "UPDATE clients 
         SET name = COALESCE($3, name),
             description = COALESCE($4, description),
             redirect_uris = COALESCE($5, redirect_uris),
             enabled = COALESCE($6, enabled)
         WHERE realm_id = $1 AND id = $2
         RETURNING *",
        realm_id,
        client_id,
        request.name,
        request.description,
        request.redirect_uris.as_ref().map(|v| v.as_slice()),
        request.enabled
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(client))
}

pub async fn delete_client(
    Path((realm_id, client_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Value>, StatusCode> {
    let result = sqlx::query!(
        "DELETE FROM clients WHERE realm_id = $1 AND id = $2",
        realm_id,
        client_id
    )
    .execute(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(Json(json!({"message": "Client deleted successfully"})))
}