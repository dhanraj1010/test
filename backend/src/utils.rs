use uuid::Uuid;
use std::collections::HashMap;

/// Generate a random API key with prefix
pub fn generate_api_key(prefix: &str) -> String {
    format!("{}_{}", prefix, Uuid::new_v4().to_string().replace("-", ""))
}

/// Validate email format (basic validation)
pub fn is_valid_email(email: &str) -> bool {
    email.contains('@') && email.len() > 3
}

/// Extract bearer token from Authorization header
pub fn extract_bearer_token(auth_header: &str) -> Option<&str> {
    if auth_header.starts_with("Bearer ") {
        Some(&auth_header[7..])
    } else {
        None
    }
}

/// Create error response map
pub fn error_response(message: &str, code: Option<&str>) -> HashMap<String, serde_json::Value> {
    let mut response = HashMap::new();
    response.insert("error".to_string(), serde_json::Value::String("API_ERROR".to_string()));
    response.insert("message".to_string(), serde_json::Value::String(message.to_string()));
    if let Some(c) = code {
        response.insert("code".to_string(), serde_json::Value::String(c.to_string()));
    }
    response
}

/// Mask sensitive data (like API keys) for logging
pub fn mask_sensitive_data(data: &str) -> String {
    if data.len() > 8 {
        format!("{}...{}", &data[..4], &data[data.len()-4..])
    } else {
        "***".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_api_key() {
        let key = generate_api_key("test");
        assert!(key.starts_with("test_"));
        assert_eq!(key.len(), 37); // "test_" + 32 chars
    }

    #[test]
    fn test_is_valid_email() {
        assert!(is_valid_email("test@example.com"));
        assert!(!is_valid_email("invalid-email"));
        assert!(!is_valid_email("@"));
    }

    #[test]
    fn test_extract_bearer_token() {
        assert_eq!(extract_bearer_token("Bearer token123"), Some("token123"));
        assert_eq!(extract_bearer_token("Invalid header"), None);
        assert_eq!(extract_bearer_token("Bearer"), None);
    }

    #[test]
    fn test_mask_sensitive_data() {
        assert_eq!(mask_sensitive_data("12345678901234"), "1234...1234");
        assert_eq!(mask_sensitive_data("short"), "***");
    }
}