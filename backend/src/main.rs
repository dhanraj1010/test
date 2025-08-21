mod config;
mod database;
mod models;
mod auth;
mod services;
mod handlers;

use axum::{
    routing::{get, post, put, delete},
    Router,
    Extension,
    response::Json,
    extract::Json as ExtractJson,
    http::StatusCode,
};
use tower_http::{
    cors::{CorsLayer, Any},
    trace::TraceLayer,
};
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use serde_json::json;

use crate::{
    config::Config,
    database::Database,
    models::{LoginRequest, LoginResponse, UserInfo, RealmInfo, HealthResponse},
    services::RedisService,
    handlers::*,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api_gateway=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;
    
    // Initialize database
    let database = Database::new(&config.database_url).await?;
    
    // Initialize Redis
    let redis_service = RedisService::new(&config.redis_url)?;
    
    // Build our application with routes
    let app = Router::new()
        .route("/health", get(health_check))
        
        // Authentication routes
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/refresh", post(auth::refresh_token))
        .route("/api/auth/logout", post(auth::logout))
        
        // Realms routes  
        .route("/api/realms", get(realms::get_realms))
        .route("/api/realms", post(realms::create_realm))
        .route("/api/realms/:id", get(realms::get_realm))
        .route("/api/realms/:id", put(realms::update_realm))
        .route("/api/realms/:id", delete(realms::delete_realm))
        .route("/api/realms/:id/switch", post(realms::switch_realm))
        
        // Users routes (realm-scoped)
        .route("/api/realms/:realm_id/users", get(users::get_users))
        .route("/api/realms/:realm_id/users", post(users::create_user))
        .route("/api/realms/:realm_id/users/:id", get(users::get_user))
        .route("/api/realms/:realm_id/users/:id", put(users::update_user))
        .route("/api/realms/:realm_id/users/:id", delete(users::delete_user))
        
        // Clients routes (realm-scoped)  
        .route("/api/realms/:realm_id/clients", get(clients::get_clients))
        .route("/api/realms/:realm_id/clients", post(clients::create_client))
        .route("/api/realms/:realm_id/clients/:id", get(clients::get_client))
        .route("/api/realms/:realm_id/clients/:id", put(clients::update_client))
        .route("/api/realms/:realm_id/clients/:id", delete(clients::delete_client))
        
        // Roles routes (realm-scoped)
        .route("/api/realms/:realm_id/roles", get(roles::get_roles))
        .route("/api/realms/:realm_id/roles", post(roles::create_role))
        .route("/api/realms/:realm_id/roles/:id", get(roles::get_role))
        .route("/api/realms/:realm_id/roles/:id", put(roles::update_role))
        .route("/api/realms/:realm_id/roles/:id", delete(roles::delete_role))
        .route("/api/realms/:realm_id/users/:user_id/roles", get(roles::get_user_roles))
        .route("/api/realms/:realm_id/users/:user_id/roles", post(roles::assign_role_to_user))
        .route("/api/realms/:realm_id/users/:user_id/roles/:role_id", delete(roles::remove_role_from_user))
        
        // API Keys routes (realm-scoped)
        .route("/api/realms/:realm_id/api-keys", get(api_keys::get_api_keys))
        .route("/api/realms/:realm_id/api-keys", post(api_keys::create_api_key))
        .route("/api/realms/:realm_id/api-keys/:id", get(api_keys::get_api_key))
        .route("/api/realms/:realm_id/api-keys/:id", put(api_keys::update_api_key))
        .route("/api/realms/:realm_id/api-keys/:id", delete(api_keys::delete_api_key))
        
        // Health and metrics
        .route("/metrics", get(metrics::get_metrics))
        
        .layer(
            tower::ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods(Any)
                        .allow_headers(Any)
                        .max_age(Duration::from_secs(3600))
                )
        )
        .layer(Extension(database))
        .layer(Extension(redis_service))
        .layer(Extension(config.clone()));

    // Start server
    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.api_host, config.api_port)).await?;
    
    tracing::info!("🚀 API Gateway Server starting on {}:{}", config.api_host, config.api_port);
    tracing::info!("🔗 Database: Connected to PostgreSQL");
    tracing::info!("🔗 Redis: Connected to Redis cache");
    tracing::info!("📊 Metrics endpoint: /metrics");
    tracing::info!("❤️  Health endpoint: /health");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

async fn health_check(
    Extension(database): Extension<Database>,
    Extension(redis): Extension<RedisService>,
) -> Json<HealthResponse> {
    let db_status = match sqlx::query("SELECT 1")
        .fetch_one(database.pool())
        .await 
    {
        Ok(_) => "healthy".to_string(),
        Err(_) => "unhealthy".to_string(),
    };

    let redis_status = match redis.ping().await {
        Ok(_) => "healthy".to_string(),
        Err(_) => "unhealthy".to_string(),
    };

    let overall_status = if db_status == "healthy" && redis_status == "healthy" {
        "healthy"
    } else {
        "unhealthy" 
    };

    Json(HealthResponse {
        status: overall_status.to_string(),
        database: db_status,
        redis: redis_status,
        uptime: "0 seconds".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

async fn login(
    Extension(database): Extension<Database>,
    Extension(config): Extension<Config>,
    ExtractJson(login_req): ExtractJson<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // Simplified login for demo
    if login_req.email == "admin@gateway.local" && login_req.password == "admin123" {
        let response = LoginResponse {
            access_token: "demo_token_12345".to_string(),
            refresh_token: "demo_refresh_12345".to_string(),
            expires_in: 3600,
            user: UserInfo {
                id: uuid::Uuid::new_v4(),
                username: "admin".to_string(),
                email: "admin@gateway.local".to_string(),
                first_name: Some("Admin".to_string()),
                last_name: Some("User".to_string()),
                roles: vec!["admin".to_string()],
            },
            realm: RealmInfo {
                id: uuid::Uuid::new_v4(),
                name: "master".to_string(),
                display_name: "Master Realm".to_string(),
                description: Some("Default master realm".to_string()),
            },
        };
        Ok(Json(response))
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}