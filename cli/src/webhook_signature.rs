use base64::Engine;
use p256::ecdsa::{signature::Verifier, Signature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;

/// Verifica uma assinatura ECDSA P-256/SHA-256 (`SHA256withECDSA`) sobre o
/// corpo bruto do webhook, usando uma chave pública X.509 (Base64 ou PEM).
pub fn verify_ecdsa(public_key: &str, signature: &str, payload: &[u8]) -> Result<bool, String> {
    let key = load_public_key(public_key)?;
    let signature_bytes = decode_base64(signature)?;
    let signature = Signature::from_der(&signature_bytes)
        .or_else(|_| Signature::from_slice(&signature_bytes))
        .map_err(|_| "assinatura ECDSA inválida (esperado Base64 de DER ou r||s)".to_string())?;
    Ok(key.verify(payload, &signature).is_ok())
}

fn load_public_key(input: &str) -> Result<VerifyingKey, String> {
    let trimmed = input.trim();
    let der = if trimmed.contains("BEGIN PUBLIC KEY") {
        let base64_body: String = trimmed
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with("-----"))
            .collect();
        decode_base64(&base64_body)?
    } else {
        decode_base64(trimmed)?
    };

    VerifyingKey::from_public_key_der(&der)
        .or_else(|_| VerifyingKey::from_sec1_bytes(&der))
        .map_err(|_| "chave pública inválida: informe a chave X.509 em Base64 (ou PEM)".to_string())
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let clean: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    base64::engine::general_purpose::STANDARD
        .decode(clean)
        .map_err(|e| format!("Base64 inválido: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::{signature::Signer, SigningKey};
    use p256::pkcs8::EncodePublicKey;
    use p256::SecretKey;

    fn test_key() -> (String, SigningKey) {
        let secret = SecretKey::from_slice(&[7u8; 32]).unwrap();
        let signing = SigningKey::from(&secret);
        let public_der = signing.verifying_key().to_public_key_der().unwrap();
        let public_b64 = base64::engine::general_purpose::STANDARD.encode(public_der.as_bytes());
        (public_b64, signing)
    }

    fn sign(signing: &SigningKey, payload: &[u8]) -> String {
        let signature: Signature = signing.sign(payload);
        let der = signature.to_der();
        base64::engine::general_purpose::STANDARD.encode(der.as_bytes())
    }

    #[test]
    fn verifies_valid_signature() {
        let (public_key, signing) = test_key();
        let payload = br#"{"id":"CHAR_1","status":"PAID"}"#;
        let signature = sign(&signing, payload);
        assert!(verify_ecdsa(&public_key, &signature, payload).unwrap());
    }

    #[test]
    fn rejects_tampered_payload() {
        let (public_key, signing) = test_key();
        let payload = br#"{"id":"CHAR_1"}"#;
        let signature = sign(&signing, payload);
        assert!(!verify_ecdsa(&public_key, &signature, br#"{"id":"CHAR_2"}"#).unwrap());
    }

    #[test]
    fn verifies_pem_public_key() {
        let (_public_key, signing) = test_key();
        let pem = signing
            .verifying_key()
            .to_public_key_pem(p256::pkcs8::LineEnding::LF)
            .unwrap();
        let payload = b"payload";
        let signature = sign(&signing, payload);
        assert!(verify_ecdsa(&pem, &signature, payload).unwrap());
    }

    #[test]
    fn rejects_invalid_base64() {
        let (public_key, _signing) = test_key();
        let payload = b"payload";
        assert!(verify_ecdsa(&public_key, "não-é-base64", payload).is_err());
    }
}
