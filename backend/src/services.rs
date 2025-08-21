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