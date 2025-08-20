use axum::{response::Json, Extension, http::StatusCode, extract::Path};
use serde_json::{Value, json};
use uuid::Uuid;
use validator::Validate;
use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::{rand_core::OsRng, SaltString};

use crate::{
    models::{CreateUserRequest, UpdateUserRequest},
    database::{Database, User},
};

pub async fn get_users(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
) -> Result<Json<Vec<User>>, StatusCode> {
    let users = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE realm_id = $1 ORDER BY created_at DESC",
        realm_id
    )
    .fetch_all(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(users))
}

pub async fn get_user(
    Path((realm_id, user_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE realm_id = $1 AND id = $2",
        realm_id,
        user_id
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(user))
}

pub async fn create_user(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
    Json(request): Json<CreateUserRequest>,
) -> Result<Json<User>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Hash password
    let argon2 = Argon2::default();
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = argon2
        .hash_password(request.password.as_bytes(), &salt)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string();

    let user = sqlx::query_as!(
        User,
        "INSERT INTO users (realm_id, username, email, password_hash, first_name, last_name) 
         VALUES ($1, $2, $3, $4, $5, $6) 
         RETURNING *",
        realm_id,
        request.username,
        request.email,
        password_hash,
        request.first_name,
        request.last_name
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

    Ok(Json(user))
}

pub async fn update_user(
    Path((realm_id, user_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
    Json(request): Json<UpdateUserRequest>,
) -> Result<Json<User>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let user = sqlx::query_as!(
        User,
        "UPDATE users 
         SET email = COALESCE($3, email),
             first_name = COALESCE($4, first_name),
             last_name = COALESCE($5, last_name),
             enabled = COALESCE($6, enabled)
         WHERE realm_id = $1 AND id = $2
         RETURNING *",
        realm_id,
        user_id,
        request.email,
        request.first_name,
        request.last_name,
        request.enabled
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(user))
}

pub async fn delete_user(
    Path((realm_id, user_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Value>, StatusCode> {
    let result = sqlx::query!(
        "DELETE FROM users WHERE realm_id = $1 AND id = $2",
        realm_id,
        user_id
    )
    .execute(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(Json(json!({"message": "User deleted successfully"})))
}