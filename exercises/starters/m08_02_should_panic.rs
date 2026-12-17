// # Panik dengan pesan jelas
//
// Test berharap `bagi_rata(10_000, 0)` panik dengan pesan `"jumlah orang tidak boleh 0"`.
//
// Sekarang fungsinya memang panik, tapi pesannya dari Rust: `attempt to divide by zero`. Tambahkan pengecekan di awal fungsi dengan `panic!` dan pesan yang diminta.

fn bagi_rata(total: u32, orang: u32) -> u32 {
    total / orang
}
