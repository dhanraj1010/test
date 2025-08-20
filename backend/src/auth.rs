use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use chrono::{Duration, Utc};
use anyhow::Result;

use crate::models::Claims;

pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtService {
    pub fn new(secret: &str) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_ref()),
            decoding_key: DecodingKey::from_secret(secret.as_ref()),
        }
    }

    pub fn generate_tokens(&self, user_id: &str, realm_id: &str, roles: &[String]) -> Result<(String, String)> {
        let now = Utc::now();
        let access_exp = now + Duration::hours(1);
        let refresh_exp = now + Duration::days(7);

        let access_claims = Claims {
            sub: user_id.to_string(),
            realm_id: realm_id.to_string(),
            roles: roles.to_vec(),
            exp: access_exp.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        let refresh_claims = Claims {
            sub: user_id.to_string(),
            realm_id: realm_id.to_string(),
            roles: vec![], // Refresh tokens don't need roles
            exp: refresh_exp.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        let access_token = encode(&Header::default(), &access_claims, &self.encoding_key)?;
        let refresh_token = encode(&Header::default(), &refresh_claims, &self.encoding_key)?;

        Ok((access_token, refresh_token))
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims> {
        let token_data = decode::<Claims>(
            token,
            &self.decoding_key,
            &Validation::default(),
        )?;

        Ok(token_data.claims)
    }
}