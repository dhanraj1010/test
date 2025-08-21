use axum::{
    extract::{Extension, Path, Json as ExtractJson},
    response::Json,
    http::StatusCode,
};
use uuid::Uuid;
use anyhow::Result;

use crate::{
    models::{CreateClientRequest, UpdateClientRequest, ClientResponse, ErrorResponse},
    services::ClientService,
    database::Database,
};

pub async fn get_clients(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<Vec<ClientResponse>>, StatusCode> {
    let client_service = ClientService::new(database.pool().clone());
    
    match client_service.get_all_in_realm(realm_id).await {
        Ok(clients) => {
            let client_responses: Vec<ClientResponse> = clients
                .into_iter()
                .map(|client| ClientResponse {
                    id: client.id,
                    client_id: client.client_id,
                    name: client.name,
                    description: client.description,
                    redirect_uris: client.redirect_uris,
                    enabled: client.enabled,
                    created_at: client.created_at,
                    updated_at: client.updated_at,
                })
                .collect();
                
            Ok(Json(client_responses))
        }
        Err(e) => {
            tracing::error!("Failed to get clients for realm {}: {}", realm_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn get_client(
    Extension(database): Extension<Database>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ClientResponse>, StatusCode> {
    let client_service = ClientService::new(database.pool().clone());
    
    match client_service.get_by_id(client_id).await {
        Ok(Some(client)) => {
            let client_response = ClientResponse {
                id: client.id,
                client_id: client.client_id,
                name: client.name,
                description: client.description,
                redirect_uris: client.redirect_uris,
                enabled: client.enabled,
                created_at: client.created_at,
                updated_at: client.updated_at,
            };
            Ok(Json(client_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to get client {}: {}", client_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn create_client(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
    ExtractJson(create_client): ExtractJson<CreateClientRequest>,
) -> Result<Json<ClientResponse>, StatusCode> {
    let client_service = ClientService::new(database.pool().clone());
    
    // Check if client with same client_id already exists in realm
    match client_service.get_by_client_id(realm_id, &create_client.client_id).await {
        Ok(Some(_)) => return Err(StatusCode::CONFLICT),
        Ok(None) => {},
        Err(e) => {
            tracing::error!("Failed to check client existence: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
    
    match client_service.create(realm_id, create_client).await {
        Ok(client) => {
            let client_response = ClientResponse {
                id: client.id,
                client_id: client.client_id,
                name: client.name,
                description: client.description,
                redirect_uris: client.redirect_uris,
                enabled: client.enabled,
                created_at: client.created_at,
                updated_at: client.updated_at,
            };
            Ok(Json(client_response))
        }
        Err(e) => {
            tracing::error!("Failed to create client: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn update_client(
    Extension(database): Extension<Database>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
    ExtractJson(update_client): ExtractJson<UpdateClientRequest>,
) -> Result<Json<ClientResponse>, StatusCode> {
    let client_service = ClientService::new(database.pool().clone());
    
    match client_service.update(client_id, update_client).await {
        Ok(Some(client)) => {
            let client_response = ClientResponse {
                id: client.id,
                client_id: client.client_id,
                name: client.name,
                description: client.description,
                redirect_uris: client.redirect_uris,
                enabled: client.enabled,
                created_at: client.created_at,
                updated_at: client.updated_at,
            };
            Ok(Json(client_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to update client {}: {}", client_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn delete_client(
    Extension(database): Extension<Database>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
) -> StatusCode {
    let client_service = ClientService::new(database.pool().clone());
    
    match client_service.delete(client_id).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(e) => {
            tracing::error!("Failed to delete client {}: {}", client_id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}