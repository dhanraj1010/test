use axum::{response::Json, Extension, http::StatusCode, extract::Path};
use serde_json::{Value, json};
use uuid::Uuid;
use validator::Validate;

use crate::{
    models::CreateRoleRequest,
    database::{Database, Role, UserRole},
};

pub async fn get_roles(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
) -> Result<Json<Vec<Role>>, StatusCode> {
    let roles = sqlx::query_as!(
        Role,
        "SELECT * FROM roles WHERE realm_id = $1 ORDER BY created_at DESC",
        realm_id
    )
    .fetch_all(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(roles))
}

pub async fn get_role(
    Path((realm_id, role_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Role>, StatusCode> {
    let role = sqlx::query_as!(
        Role,
        "SELECT * FROM roles WHERE realm_id = $1 AND id = $2",
        realm_id,
        role_id
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(role))
}

pub async fn create_role(
    Path(realm_id): Path<Uuid>,
    Extension(database): Extension<Database>,
    Json(request): Json<CreateRoleRequest>,
) -> Result<Json<Role>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let role = sqlx::query_as!(
        Role,
        "INSERT INTO roles (realm_id, name, description) 
         VALUES ($1, $2, $3) 
         RETURNING *",
        realm_id,
        request.name,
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

    Ok(Json(role))
}

pub async fn update_role(
    Path((realm_id, role_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
    Json(request): Json<CreateRoleRequest>, // Reusing CreateRoleRequest for updates
) -> Result<Json<Role>, StatusCode> {
    // Validate request
    if let Err(_) = request.validate() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let role = sqlx::query_as!(
        Role,
        "UPDATE roles 
         SET name = $3, description = $4
         WHERE realm_id = $1 AND id = $2
         RETURNING *",
        realm_id,
        role_id,
        request.name,
        request.description
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(role))
}

pub async fn delete_role(
    Path((realm_id, role_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Value>, StatusCode> {
    let result = sqlx::query!(
        "DELETE FROM roles WHERE realm_id = $1 AND id = $2",
        realm_id,
        role_id
    )
    .execute(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(Json(json!({"message": "Role deleted successfully"})))
}

pub async fn get_user_roles(
    Path((realm_id, user_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Vec<Role>>, StatusCode> {
    let roles = sqlx::query_as!(
        Role,
        "SELECT r.* FROM roles r
         JOIN user_roles ur ON r.id = ur.role_id
         WHERE r.realm_id = $1 AND ur.user_id = $2",
        realm_id,
        user_id
    )
    .fetch_all(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(roles))
}

pub async fn assign_role_to_user(
    Path((realm_id, user_id)): Path<(Uuid, Uuid)>,
    Extension(database): Extension<Database>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let role_id: Uuid = payload
        .get("role_id")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .ok_or(StatusCode::BAD_REQUEST)?;

    // Verify role belongs to the realm
    let role_exists = sqlx::query!(
        "SELECT id FROM roles WHERE id = $1 AND realm_id = $2",
        role_id,
        realm_id
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .is_some();

    if !role_exists {
        return Err(StatusCode::NOT_FOUND);
    }

    // Verify user belongs to the realm
    let user_exists = sqlx::query!(
        "SELECT id FROM users WHERE id = $1 AND realm_id = $2",
        user_id,
        realm_id
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .is_some();

    if !user_exists {
        return Err(StatusCode::NOT_FOUND);
    }

    // Assign role to user
    sqlx::query!(
        "INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) 
         ON CONFLICT (user_id, role_id) DO NOTHING",
        user_id,
        role_id
    )
    .execute(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({"message": "Role assigned to user successfully"})))
}

pub async fn remove_role_from_user(
    Path((realm_id, user_id, role_id)): Path<(Uuid, Uuid, Uuid)>,
    Extension(database): Extension<Database>,
) -> Result<Json<Value>, StatusCode> {
    let result = sqlx::query!(
        "DELETE FROM user_roles 
         WHERE user_id = $1 AND role_id = $2
         AND EXISTS (SELECT 1 FROM roles WHERE id = $2 AND realm_id = $3)",
        user_id,
        role_id,
        realm_id
    )
    .execute(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(Json(json!({"message": "Role removed from user successfully"})))
}