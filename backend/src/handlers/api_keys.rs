use axum::{response::Json, Extension, http::StatusCode, extract::Path};
use serde_json::{Value, json};
use uuid::Uuid;
use validator::Validate;
use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::{rand_core::OsRng, SaltString};
use chrono::{DateTime, Utc, Duration};

use crate::{
    models::{CreateApiKeyRequest, ApiKeyResponse},
    database::{Database, ApiKey},
};

pub async fn get_api_keys(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
) -> Result<Json<Vec<ApiKey>>, StatusCode> {
    let api_keys = sqlx::query_as!(
        ApiKey,
        "SELECT * FROM api_keys WHERE realm_id = $1 ORDER BY created_at DESC",
        realm_id
    )
    .fetch_all(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(api_keys))
}

pub async fn get_api_key(
    Path((realm_id, key_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<ApiKey>, StatusCode> {
    let api_key = sqlx::query_as!(
        ApiKey,
        "SELECT * FROM api_keys WHERE realm_id = $1 AND id = $2",
        realm_id,
        key_id
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(api_key))
}

pub async fn create_api_key(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
    Json(request): Json<CreateApiKeyRequest>,
) -> Result<Json<ApiKeyResponse>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Generate API key
    let api_key = format!("ak_{}", Uuid::new_v4().to_string().replace("-", ""));
    
    // Hash the API key for storage
    let argon2 = Argon2::default();
    let salt = SaltString::generate(&mut OsRng);
    let key_hash = argon2
        .hash_password(api_key.as_bytes(), &salt)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string();

    // Calculate expiration date
    let expires_at = request.expires_in_days
        .map(|days| Utc::now() + Duration::days(days as i64));

    let created_key = sqlx::query_as!(
        ApiKey,
        "INSERT INTO api_keys (realm_id, name, key_hash, permissions, rate_limit, expires_at) 
         VALUES ($1, $2, $3, $4, $5, $6) 
         RETURNING *",
        realm_id,
        request.name,
        key_hash,
        &request.permissions,
        request.rate_limit,
        expires_at
    )
    .fetch_one(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(ApiKeyResponse {
        id: created_key.id,
        name: created_key.name,
        key: api_key, // Return plain key only on creation
        permissions: created_key.permissions,
        rate_limit: created_key.rate_limit,
        enabled: created_key.enabled,
        expires_at: created_key.expires_at,
        created_at: created_key.created_at,
    }))
}

pub async fn update_api_key(
    Path((realm_id, key_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
    Json(payload): Json<Value>,
) -> Result<Json<ApiKey>, StatusCode> {
    let name = payload.get("name").and_then(|v| v.as_str());
    let enabled = payload.get("enabled").and_then(|v| v.as_bool());
    let rate_limit = payload.get("rate_limit").and_then(|v| v.as_i64()).map(|i| i as i32);

    let api_key = sqlx::query_as!(
        ApiKey,
        "UPDATE api_keys 
         SET name = COALESCE($3, name),
             enabled = COALESCE($4, enabled),
             rate_limit = COALESCE($5, rate_limit)
         WHERE realm_id = $1 AND id = $2
         RETURNING *",
        realm_id,
        key_id,
        name,
        enabled,
        rate_limit
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(api_key))
}

pub async fn delete_api_key(
    Path((realm_id, key_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Value>, StatusCode> {
    let result = sqlx::query!(
        "DELETE FROM api_keys WHERE realm_id = $1 AND id = $2",
        realm_id,
        key_id
    )
    .execute(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(Json(json!({"message": "API key deleted successfully"})))
}