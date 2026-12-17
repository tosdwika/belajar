fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("tidak bisa dibagi nol"));
    }
    Ok(a / b)
}
