use axum::{
    extract::{Extension, Path, Json as ExtractJson},
    response::Json,
    http::StatusCode,
};
use uuid::Uuid;
use anyhow::Result;
use serde_json::json;

use crate::{
    models::{CreateRoleRequest, UpdateRoleRequest, RoleResponse, ErrorResponse},
    services::RoleService,
    database::Database,
};

pub async fn get_roles(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<Vec<RoleResponse>>, StatusCode> {
    let role_service = RoleService::new(database.pool().clone());
    
    match role_service.get_all_in_realm(realm_id).await {
        Ok(roles) => {
            let role_responses: Vec<RoleResponse> = roles
                .into_iter()
                .map(|role| RoleResponse {
                    id: role.id,
                    name: role.name,
                    description: role.description,
                    created_at: role.created_at,
                    updated_at: role.updated_at,
                })
                .collect();
                
            Ok(Json(role_responses))
        }
        Err(e) => {
            tracing::error!("Failed to get roles for realm {}: {}", realm_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn get_role(
    Extension(database): Extension<Database>,
    Path((_realm_id, role_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<RoleResponse>, StatusCode> {
    let role_service = RoleService::new(database.pool().clone());
    
    match role_service.get_by_id(role_id).await {
        Ok(Some(role)) => {
            let role_response = RoleResponse {
                id: role.id,
                name: role.name,
                description: role.description,
                created_at: role.created_at,
                updated_at: role.updated_at,
            };
            Ok(Json(role_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to get role {}: {}", role_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn create_role(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
    ExtractJson(create_role): ExtractJson<CreateRoleRequest>,
) -> Result<Json<RoleResponse>, StatusCode> {
    let role_service = RoleService::new(database.pool().clone());
    
    // Check if role with same name already exists in realm
    match role_service.get_by_name(realm_id, &create_role.name).await {
        Ok(Some(_)) => return Err(StatusCode::CONFLICT),
        Ok(None) => {},
        Err(e) => {
            tracing::error!("Failed to check role existence: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
    
    match role_service.create(realm_id, create_role).await {
        Ok(role) => {
            let role_response = RoleResponse {
                id: role.id,
                name: role.name,
                description: role.description,
                created_at: role.created_at,
                updated_at: role.updated_at,
            };
            Ok(Json(role_response))
        }
        Err(e) => {
            tracing::error!("Failed to create role: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn update_role(
    Extension(database): Extension<Database>,
    Path((_realm_id, role_id)): Path<(Uuid, Uuid)>,
    ExtractJson(update_role): ExtractJson<UpdateRoleRequest>,
) -> Result<Json<RoleResponse>, StatusCode> {
    let role_service = RoleService::new(database.pool().clone());
    
    match role_service.update(role_id, update_role).await {
        Ok(Some(role)) => {
            let role_response = RoleResponse {
                id: role.id,
                name: role.name,
                description: role.description,
                created_at: role.created_at,
                updated_at: role.updated_at,
            };
            Ok(Json(role_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to update role {}: {}", role_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn delete_role(
    Extension(database): Extension<Database>,
    Path((_realm_id, role_id)): Path<(Uuid, Uuid)>,
) -> StatusCode {
    let role_service = RoleService::new(database.pool().clone());
    
    match role_service.delete(role_id).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(e) => {
            tracing::error!("Failed to delete role {}: {}", role_id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

pub async fn get_user_roles(
    Extension(database): Extension<Database>,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<RoleResponse>>, StatusCode> {
    let role_service = RoleService::new(database.pool().clone());
    
    match role_service.get_user_roles(user_id).await {
        Ok(roles) => {
            let role_responses: Vec<RoleResponse> = roles
                .into_iter()
                .map(|role| RoleResponse {
                    id: role.id,
                    name: role.name,
                    description: role.description,
                    created_at: role.created_at,
                    updated_at: role.updated_at,
                })
                .collect();
                
            Ok(Json(role_responses))
        }
        Err(e) => {
            tracing::error!("Failed to get user roles for user {}: {}", user_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn assign_role_to_user(
    Extension(database): Extension<Database>,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
    ExtractJson(payload): ExtractJson<serde_json::Value>,
) -> StatusCode {
    let role_service = RoleService::new(database.pool().clone());
    
    let role_id = match payload.get("role_id").and_then(|v| v.as_str()) {
        Some(id_str) => match Uuid::parse_str(id_str) {
            Ok(id) => id,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => return StatusCode::BAD_REQUEST,
    };
    
    match role_service.assign_role_to_user(user_id, role_id).await {
        Ok(true) => StatusCode::CREATED,
        Ok(false) => StatusCode::CONFLICT, // Already assigned
        Err(e) => {
            tracing::error!("Failed to assign role {} to user {}: {}", role_id, user_id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

pub async fn remove_role_from_user(
    Extension(database): Extension<Database>,
    Path((_realm_id, user_id, role_id)): Path<(Uuid, Uuid, Uuid)>,
) -> StatusCode {
    let role_service = RoleService::new(database.pool().clone());
    
    match role_service.remove_role_from_user(user_id, role_id).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(e) => {
            tracing::error!("Failed to remove role {} from user {}: {}", role_id, user_id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}