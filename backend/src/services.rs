use redis::Client as RedisClient;
use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{rand_core::OsRng, SaltString};

use crate::models::*;
use crate::database::{Realm, User, Client, Role, ApiKey};

#[derive(Clone)]
pub struct RedisService {
    client: RedisClient,
}

impl RedisService {
    pub fn new(redis_url: &str) -> Result<Self> {
        let client = RedisClient::open(redis_url)?;
        Ok(Self { client })
    }
    
    pub async fn ping(&self) -> Result<()> {
        let mut con = self.client.get_async_connection().await?;
        redis::cmd("PING").query_async::<_, String>(&mut con).await?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct RealmService {
    pool: PgPool,
}

impl RealmService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<Vec<Realm>> {
        let realms = sqlx::query_as!(
            Realm,
            "SELECT id, name, display_name, description, enabled, created_at, updated_at FROM realms ORDER BY created_at"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(realms)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Realm>> {
        let realm = sqlx::query_as!(
            Realm,
            "SELECT id, name, display_name, description, enabled, created_at, updated_at FROM realms WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(realm)
    }

    pub async fn get_by_name(&self, name: &str) -> Result<Option<Realm>> {
        let realm = sqlx::query_as!(
            Realm,
            "SELECT id, name, display_name, description, enabled, created_at, updated_at FROM realms WHERE name = $1",
            name
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(realm)
    }

    pub async fn create(&self, create_realm: CreateRealmRequest) -> Result<Realm> {
        let now = Utc::now();
        let realm = sqlx::query_as!(
            Realm,
            r#"
            INSERT INTO realms (name, display_name, description, enabled, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, name, display_name, description, enabled, created_at, updated_at
            "#,
            create_realm.name,
            create_realm.display_name,
            create_realm.description,
            create_realm.enabled.unwrap_or(true),
            now,
            now
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(realm)
    }

    pub async fn update(&self, id: Uuid, update_realm: UpdateRealmRequest) -> Result<Option<Realm>> {
        let realm = sqlx::query_as!(
            Realm,
            r#"
            UPDATE realms 
            SET display_name = COALESCE($2, display_name),
                description = COALESCE($3, description),
                enabled = COALESCE($4, enabled),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, name, display_name, description, enabled, created_at, updated_at
            "#,
            id,
            update_realm.display_name,
            update_realm.description,
            update_realm.enabled
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(realm)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM realms WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }
}

#[derive(Clone)]
pub struct UserService {
    pool: PgPool,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all_in_realm(&self, realm_id: Uuid) -> Result<Vec<User>> {
        let users = sqlx::query_as!(
            User,
            r#"
            SELECT id, realm_id, username, email, password_hash, 
                   first_name, last_name, enabled, email_verified, 
                   created_at, updated_at 
            FROM users 
            WHERE realm_id = $1 
            ORDER BY created_at
            "#,
            realm_id
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(users)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, realm_id, username, email, password_hash, 
                   first_name, last_name, enabled, email_verified, 
                   created_at, updated_at 
            FROM users 
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(user)
    }

    pub async fn get_by_email(&self, realm_id: Uuid, email: &str) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, realm_id, username, email, password_hash, 
                   first_name, last_name, enabled, email_verified, 
                   created_at, updated_at 
            FROM users 
            WHERE realm_id = $1 AND email = $2
            "#,
            realm_id,
            email
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(user)
    }

    pub async fn create(&self, realm_id: Uuid, create_user: CreateUserRequest) -> Result<User> {
        // Hash password
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2.hash_password(create_user.password.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("Failed to hash password: {}", e))?
            .to_string();

        let now = Utc::now();
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (realm_id, username, email, password_hash, first_name, last_name, enabled, email_verified, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING id, realm_id, username, email, password_hash, first_name, last_name, enabled, email_verified, created_at, updated_at
            "#,
            realm_id,
            create_user.username,
            create_user.email,
            password_hash,
            create_user.first_name,
            create_user.last_name,
            create_user.enabled.unwrap_or(true),
            create_user.email_verified.unwrap_or(false),
            now,
            now
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(user)
    }

    pub async fn verify_password(&self, user: &User, password: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(&user.password_hash)
            .map_err(|e| anyhow::anyhow!("Invalid password hash: {}", e))?;
        
        let argon2 = Argon2::default();
        Ok(argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
    }

    pub async fn update(&self, id: Uuid, update_user: UpdateUserRequest) -> Result<Option<User>> {
        let mut password_hash: Option<String> = None;
        
        if let Some(new_password) = update_user.password {
            let salt = SaltString::generate(&mut OsRng);
            let argon2 = Argon2::default();
            password_hash = Some(argon2.hash_password(new_password.as_bytes(), &salt)
                .map_err(|e| anyhow::anyhow!("Failed to hash password: {}", e))?
                .to_string());
        }

        let user = sqlx::query_as!(
            User,
            r#"
            UPDATE users 
            SET username = COALESCE($2, username),
                email = COALESCE($3, email),
                password_hash = COALESCE($4, password_hash),
                first_name = COALESCE($5, first_name),
                last_name = COALESCE($6, last_name),
                enabled = COALESCE($7, enabled),
                email_verified = COALESCE($8, email_verified),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, realm_id, username, email, password_hash, first_name, last_name, enabled, email_verified, created_at, updated_at
            "#,
            id,
            update_user.username,
            update_user.email,
            password_hash,
            update_user.first_name,
            update_user.last_name,
            update_user.enabled,
            update_user.email_verified
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(user)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }
}

#[derive(Clone)]
pub struct ClientService {
    pool: PgPool,
}

impl ClientService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all_in_realm(&self, realm_id: Uuid) -> Result<Vec<Client>> {
        let clients = sqlx::query_as!(
            Client,
            r#"
            SELECT id, realm_id, client_id, client_secret, name, description, 
                   redirect_uris, enabled, created_at, updated_at
            FROM clients 
            WHERE realm_id = $1 
            ORDER BY created_at
            "#,
            realm_id
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(clients)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Client>> {
        let client = sqlx::query_as!(
            Client,
            r#"
            SELECT id, realm_id, client_id, client_secret, name, description, 
                   redirect_uris, enabled, created_at, updated_at
            FROM clients 
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(client)
    }

    pub async fn get_by_client_id(&self, realm_id: Uuid, client_id: &str) -> Result<Option<Client>> {
        let client = sqlx::query_as!(
            Client,
            r#"
            SELECT id, realm_id, client_id, client_secret, name, description, 
                   redirect_uris, enabled, created_at, updated_at
            FROM clients 
            WHERE realm_id = $1 AND client_id = $2
            "#,
            realm_id,
            client_id
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(client)
    }

    pub async fn create(&self, realm_id: Uuid, create_client: CreateClientRequest) -> Result<Client> {
        // Generate client secret
        let client_secret = format!("cs_{}", uuid::Uuid::new_v4().to_string().replace("-", ""));
        
        let now = Utc::now();
        let client = sqlx::query_as!(
            Client,
            r#"
            INSERT INTO clients (realm_id, client_id, client_secret, name, description, redirect_uris, enabled, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id, realm_id, client_id, client_secret, name, description, redirect_uris, enabled, created_at, updated_at
            "#,
            realm_id,
            create_client.client_id,
            client_secret,
            create_client.name,
            create_client.description,
            &create_client.redirect_uris[..],
            create_client.enabled.unwrap_or(true),
            now,
            now
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(client)
    }

    pub async fn update(&self, id: Uuid, update_client: UpdateClientRequest) -> Result<Option<Client>> {
        let client = sqlx::query_as!(
            Client,
            r#"
            UPDATE clients 
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                redirect_uris = COALESCE($4, redirect_uris),
                enabled = COALESCE($5, enabled),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, realm_id, client_id, client_secret, name, description, redirect_uris, enabled, created_at, updated_at
            "#,
            id,
            update_client.name,
            update_client.description,
            update_client.redirect_uris.as_deref(),
            update_client.enabled
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(client)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM clients WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }
}

#[derive(Clone)]
pub struct RoleService {
    pool: PgPool,
}

impl RoleService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all_in_realm(&self, realm_id: Uuid) -> Result<Vec<Role>> {
        let roles = sqlx::query_as!(
            Role,
            r#"
            SELECT id, realm_id, name, description, created_at, updated_at
            FROM roles 
            WHERE realm_id = $1 
            ORDER BY name
            "#,
            realm_id
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(roles)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Role>> {
        let role = sqlx::query_as!(
            Role,
            r#"
            SELECT id, realm_id, name, description, created_at, updated_at
            FROM roles 
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(role)
    }

    pub async fn get_by_name(&self, realm_id: Uuid, name: &str) -> Result<Option<Role>> {
        let role = sqlx::query_as!(
            Role,
            r#"
            SELECT id, realm_id, name, description, created_at, updated_at
            FROM roles 
            WHERE realm_id = $1 AND name = $2
            "#,
            realm_id,
            name
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(role)
    }

    pub async fn create(&self, realm_id: Uuid, create_role: CreateRoleRequest) -> Result<Role> {
        let now = Utc::now();
        let role = sqlx::query_as!(
            Role,
            r#"
            INSERT INTO roles (realm_id, name, description, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, realm_id, name, description, created_at, updated_at
            "#,
            realm_id,
            create_role.name,
            create_role.description,
            now,
            now
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(role)
    }

    pub async fn update(&self, id: Uuid, update_role: UpdateRoleRequest) -> Result<Option<Role>> {
        let role = sqlx::query_as!(
            Role,
            r#"
            UPDATE roles 
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, realm_id, name, description, created_at, updated_at
            "#,
            id,
            update_role.name,
            update_role.description
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(role)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM roles WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }

    pub async fn get_user_roles(&self, user_id: Uuid) -> Result<Vec<Role>> {
        let roles = sqlx::query_as!(
            Role,
            r#"
            SELECT r.id, r.realm_id, r.name, r.description, r.created_at, r.updated_at
            FROM roles r
            JOIN user_roles ur ON r.id = ur.role_id
            WHERE ur.user_id = $1
            ORDER BY r.name
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(roles)
    }

    pub async fn assign_role_to_user(&self, user_id: Uuid, role_id: Uuid) -> Result<bool> {
        let now = Utc::now();
        let result = sqlx::query!(
            r#"
            INSERT INTO user_roles (user_id, role_id, assigned_at)
            VALUES ($1, $2, $3)
            ON CONFLICT (user_id, role_id) DO NOTHING
            "#,
            user_id,
            role_id,
            now
        )
        .execute(&self.pool)
        .await?;
        
        Ok(result.rows_affected() > 0)
    }

    pub async fn remove_role_from_user(&self, user_id: Uuid, role_id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2",
            user_id,
            role_id
        )
        .execute(&self.pool)
        .await?;
        
        Ok(result.rows_affected() > 0)
    }
}

#[derive(Clone)]
pub struct ApiKeyService {
    pool: PgPool,
}

impl ApiKeyService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all_in_realm(&self, realm_id: Uuid) -> Result<Vec<ApiKey>> {
        let keys = sqlx::query_as!(
            ApiKey,
            r#"
            SELECT id, realm_id, user_id, name, key_hash, permissions, 
                   rate_limit, enabled, expires_at, last_used_at, 
                   created_at, updated_at
            FROM api_keys 
            WHERE realm_id = $1 
            ORDER BY created_at DESC
            "#,
            realm_id
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(keys)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<ApiKey>> {
        let key = sqlx::query_as!(
            ApiKey,
            r#"
            SELECT id, realm_id, user_id, name, key_hash, permissions, 
                   rate_limit, enabled, expires_at, last_used_at, 
                   created_at, updated_at
            FROM api_keys 
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(key)
    }

    pub async fn get_by_key_hash(&self, key_hash: &str) -> Result<Option<ApiKey>> {
        let key = sqlx::query_as!(
            ApiKey,
            r#"
            SELECT id, realm_id, user_id, name, key_hash, permissions, 
                   rate_limit, enabled, expires_at, last_used_at, 
                   created_at, updated_at
            FROM api_keys 
            WHERE key_hash = $1
            "#,
            key_hash
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(key)
    }

    pub async fn create(&self, realm_id: Uuid, user_id: Option<Uuid>, create_key: CreateApiKeyRequest) -> Result<(ApiKey, String)> {
        // Generate API key
        let api_key = format!("ak_{}", uuid::Uuid::new_v4().to_string().replace("-", ""));
        
        // Hash the key for storage
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let key_hash = argon2.hash_password(api_key.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("Failed to hash API key: {}", e))?
            .to_string();

        let now = Utc::now();
        let stored_key = sqlx::query_as!(
            ApiKey,
            r#"
            INSERT INTO api_keys (realm_id, user_id, name, key_hash, permissions, rate_limit, enabled, expires_at, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING id, realm_id, user_id, name, key_hash, permissions, rate_limit, enabled, expires_at, last_used_at, created_at, updated_at
            "#,
            realm_id,
            user_id,
            create_key.name,
            key_hash,
            &create_key.permissions[..],
            create_key.rate_limit,
            true, // Always enabled on creation
            create_key.expires_at,
            now,
            now
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok((stored_key, api_key))
    }

    pub async fn update(&self, id: Uuid, update_key: UpdateApiKeyRequest) -> Result<Option<ApiKey>> {
        let key = sqlx::query_as!(
            ApiKey,
            r#"
            UPDATE api_keys 
            SET name = COALESCE($2, name),
                permissions = COALESCE($3, permissions),
                rate_limit = COALESCE($4, rate_limit),
                enabled = COALESCE($5, enabled),
                expires_at = COALESCE($6, expires_at),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, realm_id, user_id, name, key_hash, permissions, rate_limit, enabled, expires_at, last_used_at, created_at, updated_at
            "#,
            id,
            update_key.name,
            update_key.permissions.as_deref(),
            update_key.rate_limit,
            update_key.enabled,
            update_key.expires_at
        )
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(key)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM api_keys WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }

    pub async fn update_last_used(&self, id: Uuid) -> Result<()> {
        sqlx::query!(
            "UPDATE api_keys SET last_used_at = NOW() WHERE id = $1",
            id
        )
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
}