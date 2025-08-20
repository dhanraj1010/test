use axum::{response::Json, Extension, http::StatusCode, extract::Path};
use serde_json::{Value, json};
use uuid::Uuid;
use validator::Validate;

use crate::{
    models::{CreateRealmRequest, UpdateRealmRequest},
    database::{Database, Realm},
};

pub async fn get_realms(
    Extension(database): Extension<Database>,
) -> Result<Json<Vec<Realm>>, StatusCode> {
    let realms = sqlx::query_as!(
        Realm,
        "SELECT * FROM realms ORDER BY created_at DESC"
    )
    .fetch_all(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(realms))
}

pub async fn get_realm(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
) -> Result<Json<Realm>, StatusCode> {
    let realm = sqlx::query_as!(
        Realm,
        "SELECT * FROM realms WHERE id = $1",
        realm_id
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(realm))
}

pub async fn create_realm(
    Extension(database): Extension<Database>,
    Json(request): Json<CreateRealmRequest>,
) -> Result<Json<Realm>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let realm = sqlx::query_as!(
        Realm,
        "INSERT INTO realms (name, display_name, description) 
         VALUES ($1, $2, $3) 
         RETURNING *",
        request.name,
        request.display_name,
        request.description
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

    Ok(Json(realm))
}

pub async fn update_realm(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
    Json(request): Json<UpdateRealmRequest>,
) -> Result<Json<Realm>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let realm = sqlx::query_as!(
        Realm,
        "UPDATE realms 
         SET display_name = COALESCE($2, display_name),
             description = COALESCE($3, description),
             enabled = COALESCE($4, enabled)
         WHERE id = $1
         RETURNING *",
        realm_id,
        request.display_name,
        request.description,
        request.enabled
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(realm))
}

pub async fn delete_realm(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
) -> Result<Json<Value>, StatusCode> {
    let result = sqlx::query!(
        "DELETE FROM realms WHERE id = $1",
        realm_id
    )
    .execute(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(Json(json!({"message": "Realm deleted successfully"})))
}

pub async fn switch_realm(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
) -> Result<Json<Value>, StatusCode> {
    // TODO: Implement realm switching logic
    Ok(Json(json!({"message": "Realm switch endpoint - TODO"})))
}