// # Baca port dengan aman
//
// `port_dari` menerima isi `APP_PORT` (bisa `None` kalau tidak diisi).
//
// - `None` → `Ok(8000)`
// - `"9000"` → `Ok(9000)`
// - bukan angka atau lebih dari 65535 → `Err` dengan pesan persis `"APP_PORT harus angka 1-65535, isinya: <isi>"`
//
// Sekarang fungsi ini panik kalau isinya salah. Ganti `.unwrap()` dengan `.map_err(...)`.

fn port_dari(nilai: Option<&str>) -> Result<u16, String> {
    let teks = nilai.unwrap_or("8000");
    Ok(teks.parse().unwrap())
}
