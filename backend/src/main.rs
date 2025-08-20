mod config;
mod database;
mod models;
mod handlers;
mod middleware;
mod auth;
mod services;
mod utils;

use axum::{
    routing::{get, post, put, delete},
    Router,
    Extension,
    middleware as axum_middleware,
};
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
    compression::CompressionLayer,
    timeout::TimeoutLayer,
};
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::Config,
    database::Database,
    handlers::{
        auth::*,
        realms::*,
        clients::*,
        users::*,
        roles::*,
        api_keys::*,
        proxy::*,
        health::*,
        metrics::*,
    },
    middleware::{auth_middleware, rate_limit_middleware, cors_middleware},
    services::RedisService,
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
    database.migrate().await?;
    
    // Initialize Redis
    let redis_service = RedisService::new(&config.redis_url)?;
    
    // Build our application with routes
    let app = create_router()
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(TimeoutLayer::new(Duration::from_secs(30)))
                .layer(cors_middleware())
                .layer(axum_middleware::from_fn(rate_limit_middleware))
                .layer(Extension(database))
                .layer(Extension(redis_service))
                .layer(Extension(config.clone()))
        );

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

fn create_router() -> Router {
    Router::new()
        // Health and monitoring
        .route("/health", get(health_check))
        .route("/metrics", get(get_metrics))
        
        // Authentication routes
        .route("/api/auth/login", post(login))
        .route("/api/auth/register", post(register))
        .route("/api/auth/refresh", post(refresh_token))
        .route("/api/auth/logout", post(logout))
        
        // Realm management (multi-tenancy)
        .route("/api/realms", get(get_realms).post(create_realm))
        .route("/api/realms/:realm_id", get(get_realm).put(update_realm).delete(delete_realm))
        .route("/api/realms/:realm_id/switch", post(switch_realm))
        
        // OAuth2 Client management
        .route("/api/realms/:realm_id/clients", get(get_clients).post(create_client))
        .route("/api/realms/:realm_id/clients/:client_id", 
               get(get_client).put(update_client).delete(delete_client))
        
        // User management
        .route("/api/realms/:realm_id/users", get(get_users).post(create_user))
        .route("/api/realms/:realm_id/users/:user_id", 
               get(get_user).put(update_user).delete(delete_user))
        
        // Role management  
        .route("/api/realms/:realm_id/roles", get(get_roles).post(create_role))
        .route("/api/realms/:realm_id/roles/:role_id", 
               get(get_role).put(update_role).delete(delete_role))
        .route("/api/realms/:realm_id/users/:user_id/roles", 
               get(get_user_roles).post(assign_role_to_user))
        .route("/api/realms/:realm_id/users/:user_id/roles/:role_id", 
               delete(remove_role_from_user))
        
        // API Key management
        .route("/api/realms/:realm_id/api-keys", get(get_api_keys).post(create_api_key))
        .route("/api/realms/:realm_id/api-keys/:key_id", 
               get(get_api_key).put(update_api_key).delete(delete_api_key))
        
        // Request proxying
        .route("/api/proxy/*path", 
               get(proxy_request).post(proxy_request).put(proxy_request).delete(proxy_request))
}