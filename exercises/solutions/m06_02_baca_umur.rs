use std::num::ParseIntError;

fn baca_umur(teks: &str) -> Result<u8, ParseIntError> {
    let umur: u8 = teks.trim().parse()?;
    Ok(umur)
}
