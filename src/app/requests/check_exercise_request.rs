use serde::Deserialize;

const MAX_CODE_BYTES: usize = 64 * 1024;

#[derive(Deserialize)]
pub struct CheckExerciseRequest {
    pub code: String,
}

impl CheckExerciseRequest {
    /// Pesan error untuk ditampilkan di bawah kotak kode, mirip `$errors` di Laravel.
    pub fn validate(&self) -> Result<(), String> {
        if self.code.trim().is_empty() {
            return Err("Kodenya masih kosong. Tulis kodenya dulu, lalu cek lagi.".into());
        }
        if self.code.len() > MAX_CODE_BYTES {
            return Err("Kodenya terlalu panjang. Maksimal 64 KB.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(code: &str) -> CheckExerciseRequest {
        CheckExerciseRequest { code: code.into() }
    }

    #[test]
    fn rejects_empty_and_too_long_code() {
        assert!(request("  \n ").validate().is_err());
        assert!(request(&"a".repeat(MAX_CODE_BYTES + 1)).validate().is_err());
    }

    #[test]
    fn accepts_normal_code() {
        assert!(request("fn main() {}").validate().is_ok());
        assert!(request(&"a".repeat(MAX_CODE_BYTES)).validate().is_ok());
    }
}
