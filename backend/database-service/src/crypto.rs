use aes_gcm::{aead::{Aead, KeyInit, OsRng, rand_core::RngCore}, Aes256Gcm, Nonce};
use base64::{engine::general_purpose::STANDARD, Engine};

use crate::error::ServerError;

const ENCRYPTION_UNAVAILABLE: &str =
    "Secure simulation resume is unavailable because progress encryption is not configured correctly";

fn decode_key(encoded: &str) -> Result<Vec<u8>, ServerError> {
    let key = STANDARD
        .decode(encoded)
        .map_err(|_| ServerError::ServiceUnavailable(ENCRYPTION_UNAVAILABLE.into()))?;
    if key.len() != 32 {
        return Err(ServerError::ServiceUnavailable(ENCRYPTION_UNAVAILABLE.into()));
    }
    Ok(key)
}

fn configured_key() -> Result<Vec<u8>, ServerError> {
    let encoded = std::env::var("PROGRESS_ENCRYPTION_KEY")
        .map_err(|_| ServerError::ServiceUnavailable(ENCRYPTION_UNAVAILABLE.into()))?;
    decode_key(&encoded)
}

pub fn encrypt(plaintext: &[u8]) -> Result<(String, i16), ServerError> {
    let key = configured_key()?;
    let encrypted = encrypt_with_key(plaintext, &key)?;
    let version = std::env::var("PROGRESS_ENCRYPTION_KEY_VERSION").unwrap_or_else(|_| "1".into())
        .parse::<i16>().map_err(|_| ServerError::ServiceUnavailable(ENCRYPTION_UNAVAILABLE.into()))?;
    Ok((encrypted, version))
}

fn encrypt_with_key(plaintext: &[u8], key: &[u8]) -> Result<String, ServerError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| ServerError::Internal("Progress encryption key must be 32 bytes".into()))?;
    let mut nonce_bytes = [0u8; 12]; OsRng.fill_bytes(&mut nonce_bytes);
    let encrypted = cipher.encrypt(Nonce::from_slice(&nonce_bytes), plaintext)
        .map_err(|_| ServerError::Internal("Could not encrypt simulation state".into()))?;
    Ok(format!("{}.{}", STANDARD.encode(nonce_bytes), STANDARD.encode(encrypted)))
}

pub fn decrypt(value: &str) -> Result<Vec<u8>, ServerError> {
    let key = configured_key()?;
    decrypt_with_key(value, &key)
}

fn decrypt_with_key(value: &str, key: &[u8]) -> Result<Vec<u8>, ServerError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| ServerError::Internal("Progress encryption key must be 32 bytes".into()))?;
    let (nonce, ciphertext) = value.split_once('.').ok_or_else(|| ServerError::Internal("Invalid encrypted state".into()))?;
    let nonce = STANDARD.decode(nonce).map_err(|_| ServerError::Internal("Invalid encrypted state".into()))?;
    let ciphertext = STANDARD.decode(ciphertext).map_err(|_| ServerError::Internal("Invalid encrypted state".into()))?;
    cipher.decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|_| ServerError::Internal("Could not decrypt simulation state".into()))
}

#[cfg(test)]
mod tests {
    use super::{decode_key, decrypt_with_key, encrypt_with_key};
    use base64::{engine::general_purpose::STANDARD, Engine};

    #[test]
    fn validates_configured_key_material() {
        assert!(decode_key("not-base64").is_err());
        assert!(decode_key(&STANDARD.encode([3u8; 31])).is_err());
        assert_eq!(decode_key(&STANDARD.encode([3u8; 32])).unwrap(), [3u8; 32]);
    }

    #[test]
    fn encrypts_with_random_nonce_and_round_trips() {
        let key = [7u8; 32];
        let first = encrypt_with_key(b"sensitive intervention", &key).unwrap();
        let second = encrypt_with_key(b"sensitive intervention", &key).unwrap();
        assert_ne!(first, second);
        assert_eq!(decrypt_with_key(&first, &key).unwrap(), b"sensitive intervention");
        assert!(!first.contains("sensitive"));
    }

    #[test]
    fn rejects_tampered_ciphertext() {
        let key = [9u8; 32];
        let mut encrypted = encrypt_with_key(b"report", &key).unwrap();
        encrypted.push('A');
        assert!(decrypt_with_key(&encrypted, &key).is_err());
    }
}
