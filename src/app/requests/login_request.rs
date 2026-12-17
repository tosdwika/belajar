use serde::Deserialize;

/// Batas panjang supaya password super panjang tidak bisa dipakai membebani hash argon2.
const MAX_USERNAME_CHARS: usize = 64;
const MAX_PASSWORD_BYTES: usize = 1024;
/// Dipakai juga oleh perintah `user:create`.
pub const MIN_PASSWORD_CHARS: usize = 8;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

impl LoginRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.username.trim().is_empty() || self.password.is_empty() {
            return Err("Isi nama pengguna dan password dulu.".into());
        }
        if self.username.chars().count() > MAX_USERNAME_CHARS
            || self.password.len() > MAX_PASSWORD_BYTES
        {
            return Err("Nama pengguna atau password terlalu panjang.".into());
        }
        Ok(())
    }
}

/// Aturan nama pengguna untuk akun baru: huruf, angka, titik, garis bawah, atau tanda minus.
pub fn validate_new_username(username: &str) -> Result<(), String> {
    let valid_chars = username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if username.is_empty() || username.chars().count() > MAX_USERNAME_CHARS || !valid_chars {
        return Err(format!(
            "Nama pengguna harus 1-{MAX_USERNAME_CHARS} karakter: huruf, angka, titik, garis bawah, atau tanda minus."
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(username: &str, password: &str) -> LoginRequest {
        LoginRequest {
            username: username.into(),
            password: password.into(),
        }
    }

    #[test]
    fn login_needs_both_fields_within_limits() {
        assert!(request("dwika", "rahasia").validate().is_ok());
        assert!(request("  ", "rahasia").validate().is_err());
        assert!(request("dwika", "").validate().is_err());
        assert!(
            request("dwika", &"a".repeat(MAX_PASSWORD_BYTES + 1))
                .validate()
                .is_err()
        );
    }

    #[test]
    fn new_username_uses_simple_characters() {
        assert!(validate_new_username("dwika.tech_01").is_ok());
        assert!(validate_new_username("").is_err());
        assert!(validate_new_username("dwi ka").is_err());
        assert!(validate_new_username("dwika<script>").is_err());
    }
}
