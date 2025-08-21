use axum::{
    extract::{Extension, Path, Json as ExtractJson},
    response::Json,
    http::StatusCode,
};
use uuid::Uuid;
use anyhow::Result;

use crate::{
    models::{CreateUserRequest, UpdateUserRequest, UserResponse, ErrorResponse},
    services::UserService,
    database::Database,
};

pub async fn get_users(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<Vec<UserResponse>>, StatusCode> {
    let user_service = UserService::new(database.pool().clone());
    
    match user_service.get_all_in_realm(realm_id).await {
        Ok(users) => {
            let user_responses: Vec<UserResponse> = users
                .into_iter()
                .map(|user| UserResponse {
                    id: user.id,
                    username: user.username,
                    email: user.email,
                    first_name: user.first_name,
                    last_name: user.last_name,
                    enabled: user.enabled,
                    email_verified: user.email_verified,
                    created_at: user.created_at,
                    updated_at: user.updated_at,
                })
                .collect();
                
            Ok(Json(user_responses))
        }
        Err(e) => {
            tracing::error!("Failed to get users for realm {}: {}", realm_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn get_user(
    Extension(database): Extension<Database>,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<UserResponse>, StatusCode> {
    let user_service = UserService::new(database.pool().clone());
    
    match user_service.get_by_id(user_id).await {
        Ok(Some(user)) => {
            let user_response = UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                first_name: user.first_name,
                last_name: user.last_name,
                enabled: user.enabled,
                email_verified: user.email_verified,
                created_at: user.created_at,
                updated_at: user.updated_at,
            };
            Ok(Json(user_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to get user {}: {}", user_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn create_user(
    Extension(database): Extension<Database>,
    Path(realm_id): Path<Uuid>,
    ExtractJson(create_user): ExtractJson<CreateUserRequest>,
) -> Result<Json<UserResponse>, StatusCode> {
    let user_service = UserService::new(database.pool().clone());
    
    // Check if user with same email already exists in realm
    match user_service.get_by_email(realm_id, &create_user.email).await {
        Ok(Some(_)) => return Err(StatusCode::CONFLICT),
        Ok(None) => {},
        Err(e) => {
            tracing::error!("Failed to check user existence: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
    
    match user_service.create(realm_id, create_user).await {
        Ok(user) => {
            let user_response = UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                first_name: user.first_name,
                last_name: user.last_name,
                enabled: user.enabled,
                email_verified: user.email_verified,
                created_at: user.created_at,
                updated_at: user.updated_at,
            };
            Ok(Json(user_response))
        }
        Err(e) => {
            tracing::error!("Failed to create user: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn update_user(
    Extension(database): Extension<Database>,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
    ExtractJson(update_user): ExtractJson<UpdateUserRequest>,
) -> Result<Json<UserResponse>, StatusCode> {
    let user_service = UserService::new(database.pool().clone());
    
    match user_service.update(user_id, update_user).await {
        Ok(Some(user)) => {
            let user_response = UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                first_name: user.first_name,
                last_name: user.last_name,
                enabled: user.enabled,
                email_verified: user.email_verified,
                created_at: user.created_at,
                updated_at: user.updated_at,
            };
            Ok(Json(user_response))
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("Failed to update user {}: {}", user_id, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn delete_user(
    Extension(database): Extension<Database>,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
) -> StatusCode {
    let user_service = UserService::new(database.pool().clone());
    
    match user_service.delete(user_id).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(e) => {
            tracing::error!("Failed to delete user {}: {}", user_id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}