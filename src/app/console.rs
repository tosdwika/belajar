//! Perintah terminal, seperti `php artisan` di Laravel:
//! `rust-learn user:create <nama>` membuat akun (atau mengganti password akun itu).

use std::io::{BufRead, IsTerminal};

use sqlx::SqlitePool;

use crate::app::models::user::User;
use crate::app::requests::login_request::{MIN_PASSWORD_CHARS, validate_new_username};

pub async fn run(db: &SqlitePool, args: &[String]) -> anyhow::Result<()> {
    match args {
        [command, username] if command == "user:create" => create_user(db, username).await,
        _ => anyhow::bail!(
            "Perintah tidak dikenal. Yang tersedia:\n  user:create <nama>   buat akun atau ganti passwordnya"
        ),
    }
}

async fn create_user(db: &SqlitePool, username: &str) -> anyhow::Result<()> {
    validate_new_username(username).map_err(anyhow::Error::msg)?;

    let password = read_password(username)?;
    if password.chars().count() < MIN_PASSWORD_CHARS {
        anyhow::bail!("Password minimal {MIN_PASSWORD_CHARS} karakter. Akun tidak diubah.");
    }

    if User::save(db, username, &password).await? {
        println!("Akun {username} dibuat. Sekarang bisa masuk lewat halaman /login.");
    } else {
        println!("Password {username} diganti. Semua login lama akun ini sudah dikeluarkan.");
    }
    Ok(())
}

/// Di terminal: diketik dua kali tanpa tampil di layar (docker exec -it).
/// Tanpa terminal (dikirim lewat pipe untuk script): dibaca satu baris dari stdin.
fn read_password(username: &str) -> anyhow::Result<String> {
    if !std::io::stdin().is_terminal() {
        let mut line = String::new();
        std::io::stdin().lock().read_line(&mut line)?;
        return Ok(line.trim_end_matches(['\r', '\n']).to_string());
    }

    let password = rpassword::prompt_password(format!("Password baru untuk {username}: "))?;
    if rpassword::prompt_password("Ketik lagi password-nya: ")? != password {
        anyhow::bail!("Kedua password tidak sama. Akun tidak diubah.");
    }
    Ok(password)
}
