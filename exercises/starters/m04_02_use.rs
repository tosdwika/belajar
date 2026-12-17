// # Laci di dalam laci
//
// Fungsi `beranda` di modul `controllers` ingin memakai `nama_toko` dari modul `models`, tapi Rust belum menemukannya.
//
// Tambahkan satu baris `use` di dalam modul `controllers`. Petunjuk: alamat lengkapnya `crate::app::models::nama_toko`.

mod app {
    pub mod models {
        pub fn nama_toko() -> String {
            String::from("Toko Rust")
        }
    }

    pub mod controllers {
        pub fn beranda() -> String {
            format!("Selamat datang di {}", nama_toko())
        }
    }
}
