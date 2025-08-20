use redis::{Client, Connection, Commands};
use anyhow::Result;

#[derive(Clone)]
pub struct RedisService {
    client: Client,
}

impl RedisService {
    pub fn new(redis_url: &str) -> Result<Self> {
        let client = Client::open(redis_url)?;
        Ok(Self { client })
    }

    pub async fn ping(&self) -> Result<String> {
        let mut conn = self.client.get_connection()?;
        let pong: String = conn.ping()?;
        Ok(pong)
    }

    pub async fn set(&self, key: &str, value: &str, expiry_secs: Option<u64>) -> Result<()> {
        let mut conn = self.client.get_connection()?;
        if let Some(exp) = expiry_secs {
            conn.set_ex(key, value, exp)?;
        } else {
            conn.set(key, value)?;
        }
        Ok(())
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>> {
        let mut conn = self.client.get_connection()?;
        let value: Option<String> = conn.get(key)?;
        Ok(value)
    }

    pub async fn delete(&self, key: &str) -> Result<()> {
        let mut conn = self.client.get_connection()?;
        conn.del(key)?;
        Ok(())
    }

    pub async fn increment(&self, key: &str) -> Result<i64> {
        let mut conn = self.client.get_connection()?;
        let count: i64 = conn.incr(key, 1)?;
        Ok(count)
    }

    pub async fn increment_with_expiry(&self, key: &str, expiry_secs: u64) -> Result<i64> {
        let mut conn = self.client.get_connection()?;
        let count: i64 = conn.incr(key, 1)?;
        if count == 1 {
            conn.expire(key, expiry_secs as i64)?;
        }
        Ok(count)
    }
}