fn harga_setelah_pajak(harga: u32) -> u32 {
    harga + harga * 11 / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pajak_sebelas_persen() {
        assert_eq!(harga_setelah_pajak(100_000), 111_000);
    }
}
