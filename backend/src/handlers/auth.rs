use axum::{response::Json, Extension, http::StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{rand_core::OsRng, SaltString};

use crate::{
    models::{LoginRequest, LoginResponse, UserInfo, RealmInfo},
    database::Database,
    auth::JwtService,
    config::Config,
};

pub async fn login(
    Extension(database): Extension<Database>,
    Extension(config): Extension<Config>,
    Json(login_req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // Get realm (default to master if not specified)
    let realm_name = login_req.realm.unwrap_or_else(|| "master".to_string());
    
    let realm = sqlx::query_as!(
        crate::database::Realm,
        "SELECT * FROM realms WHERE name = $1 AND enabled = true",
        realm_name
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::BAD_REQUEST)?;

    // Get user
    let user = sqlx::query_as!(
        crate::database::User,
        "SELECT * FROM users WHERE realm_id = $1 AND email = $2 AND enabled = true",
        realm.id,
        login_req.email
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    // Verify password
    let argon2 = Argon2::default();
    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if argon2.verify_password(login_req.password.as_bytes(), &parsed_hash).is_err() {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Get user roles
    let roles = sqlx::query!(
        "SELECT r.name FROM roles r 
         JOIN user_roles ur ON r.id = ur.role_id 
         WHERE ur.user_id = $1",
        user.id
    )
    .fetch_all(database.pool())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .into_iter()
    .map(|row| row.name)
    .collect();

    // Generate JWT tokens
    let jwt_service = JwtService::new(&config.jwt_secret);
    let (access_token, refresh_token) = jwt_service
        .generate_tokens(&user.id.to_string(), &realm.id.to_string(), &roles)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LoginResponse {
        access_token,
        refresh_token,
        expires_in: config.jwt_expiration_hours * 3600,
        user: UserInfo {
            id: user.id,
            username: user.username,
            email: user.email,
            first_name: user.first_name,
            last_name: user.last_name,
            roles,
        },
        realm: RealmInfo {
            id: realm.id,
            name: realm.name,
            display_name: realm.display_name,
            description: realm.description,
        },
    }))
}

pub async fn register(
    Extension(database): Extension<Database>,
    Extension(config): Extension<Config>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    // TODO: Implement user registration
    Ok(Json(json!({"message": "Registration endpoint - TODO"})))
}

pub async fn refresh_token(
    Extension(database): Extension<Database>,
    Extension(config): Extension<Config>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    // TODO: Implement token refresh
    Ok(Json(json!({"message": "Refresh token endpoint - TODO"})))
}

pub async fn logout(
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    // TODO: Implement logout (blacklist tokens)
    Ok(Json(json!({"message": "Logout endpoint - TODO"})))
}