use axum::{
    extract::{Extension, Path, Json as ExtractJson},
    response::Json,
    http::StatusCode,
};
use uuid::Uuid;
use anyhow::Result;

use crate::{
    models::{CreateApiKeyRequest, UpdateApiKeyRequest, ApiKeyResponse, ApiKeyWithSecretResponse, ErrorResponse},
    services::ApiKeyService,
    database::Database,
};

pub async fn get_api_keys(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<Vec<ApiKeyResponse>>, StatusCode> {
    let api_key_service = ApiKeyService::new(database.pool().clone());
    
    match api_key_service.get_all_in_realm(realm_id).await {
        Ok(keys) => {
            let key_responses: Vec<ApiKeyResponse> = keys
                .into_iter()
                .map(|key| ApiKeyResponse {
                    id: key.id,
                    name: key.name,
                    key_preview: format!("ak_****{}", &key.key_hash.chars().take(8).collect::<String>()),
                    permissions: key.permissions,
                    rate_limit: key.rate_limit,
                    enabled: key.enabled,
                    expires_at: key.expires_at,
                    last_used_at: key.last_used_at,
                    created_at: key.created_at,
                    updated_at: key.updated_at,
                })
                .collect();
                
            Ok(Json(key_responses))
        }
        Err(e) => {
            tracing::error!("Failed to get API keys for realm {}: {}", realm_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn get_api_key(
    Extension(database): Extension<Database>,
    Path((_realm_id, key_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiKeyResponse>, StatusCode> {
    let api_key_service = ApiKeyService::new(database.pool().clone());
    
    match api_key_service.get_by_id(key_id).await {
        Ok(Some(key)) => {
            let key_response = ApiKeyResponse {
                id: key.id,
                name: key.name,
                key_preview: format!("ak_****{}", &key.key_hash.chars().take(8).collect::<String>()),
                permissions: key.permissions,
                rate_limit: key.rate_limit,
                enabled: key.enabled,
                expires_at: key.expires_at,
                last_used_at: key.last_used_at,
                created_at: key.created_at,
                updated_at: key.updated_at,
            };
            Ok(Json(key_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to get API key {}: {}", key_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn create_api_key(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
    ExtractJson(create_key): ExtractJson<CreateApiKeyRequest>,
) -> Result<Json<ApiKeyWithSecretResponse>, StatusCode> {
    let api_key_service = ApiKeyService::new(database.pool().clone());
    
    // TODO: Get user_id from JWT token when authentication middleware is implemented
    let user_id = None;
    
    match api_key_service.create(realm_id, user_id, create_key).await {
        Ok((stored_key, api_key)) => {
            let key_response = ApiKeyWithSecretResponse {
                id: stored_key.id,
                name: stored_key.name,
                api_key,  // Return the actual key only on creation
                permissions: stored_key.permissions,
                rate_limit: stored_key.rate_limit,
                enabled: stored_key.enabled,
                expires_at: stored_key.expires_at,
                created_at: stored_key.created_at,
            };
            Ok(Json(key_response))
        }
        Err(e) => {
            tracing::error!("Failed to create API key: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn update_api_key(
    Extension(database): Extension<Database>,
    Path((_realm_id, key_id)): Path<(Uuid, Uuid)>,
    ExtractJson(update_key): ExtractJson<UpdateApiKeyRequest>,
) -> Result<Json<ApiKeyResponse>, StatusCode> {
    let api_key_service = ApiKeyService::new(database.pool().clone());
    
    match api_key_service.update(key_id, update_key).await {
        Ok(Some(key)) => {
            let key_response = ApiKeyResponse {
                id: key.id,
                name: key.name,
                key_preview: format!("ak_****{}", &key.key_hash.chars().take(8).collect::<String>()),
                permissions: key.permissions,
                rate_limit: key.rate_limit,
                enabled: key.enabled,
                expires_at: key.expires_at,
                last_used_at: key.last_used_at,
                created_at: key.created_at,
                updated_at: key.updated_at,
            };
            Ok(Json(key_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to update API key {}: {}", key_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn delete_api_key(
    Extension(database): Extension<Database>,
    Path((_realm_id, key_id)): Path<(Uuid, Uuid)>,
) -> StatusCode {
    let api_key_service = ApiKeyService::new(database.pool().clone());
    
    match api_key_service.delete(key_id).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(e) => {
            tracing::error!("Failed to delete API key {}: {}", key_id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}