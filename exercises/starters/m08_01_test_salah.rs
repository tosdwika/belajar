// # Test yang salah hitung
//
// Fungsi `harga_setelah_pajak` menambahkan pajak 11 persen, dan fungsinya **sudah benar**.
//
// Yang salah justru test di bawahnya: angka harapannya keliru. Hitung ulang 100_000 + 11 persen, lalu perbaiki angka di test. Jangan ubah fungsinya.

fn harga_setelah_pajak(harga: u32) -> u32 {
    harga + harga * 11 / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pajak_sebelas_persen() {
        assert_eq!(harga_setelah_pajak(100_000), 110_000);
    }
}
