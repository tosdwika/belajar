fn port_dari(nilai: Option<&str>) -> Result<u16, String> {
    let teks = nilai.unwrap_or("8000");
    teks.parse()
        .map_err(|_| format!("APP_PORT harus angka 1-65535, isinya: {teks}"))
}
