use serde::{Deserialize, Serialize};

use super::common::de_string_or_int_opt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicKey {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(
        default,
        deserialize_with = "de_string_or_int_opt",
        skip_serializing_if = "Option::is_none"
    )]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePublicKeyRequest {
    #[serde(rename = "type")]
    pub key_type: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_key_deserialization_with_integer_created_at() {
        let json = r#"{
            "public_key": "MIIBIjANBgkqhkiG9w0...",
            "created_at": 1580237849044
        }"#;
        let key: PublicKey = serde_json::from_str(json).unwrap();
        assert_eq!(key.public_key.as_deref(), Some("MIIBIjANBgkqhkiG9w0..."));
        assert_eq!(key.created_at.as_deref(), Some("1580237849044"));
        assert!(key.id.is_none());
    }

    #[test]
    fn public_key_deserialization_with_string_created_at() {
        let json = r#"{
            "public_key": "chave",
            "created_at": "1580237849044"
        }"#;
        let key: PublicKey = serde_json::from_str(json).unwrap();
        assert_eq!(key.created_at.as_deref(), Some("1580237849044"));
    }

    #[test]
    fn create_public_key_request_serialization() {
        let request = CreatePublicKeyRequest {
            key_type: "webhook".to_string(),
        };
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["type"], "webhook");
    }
}
