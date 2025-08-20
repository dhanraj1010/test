use axum::{response::Json, Extension};
use crate::{models::HealthResponse, database::Database, services::RedisService};

pub async fn health_check(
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
        uptime: "0 seconds".to_string(), // TODO: Calculate actual uptime
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}