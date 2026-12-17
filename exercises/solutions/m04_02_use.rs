mod app {
    pub mod models {
        pub fn nama_toko() -> String {
            String::from("Toko Rust")
        }
    }

    pub mod controllers {
        use crate::app::models::nama_toko;

        pub fn beranda() -> String {
            format!("Selamat datang di {}", nama_toko())
        }
    }
}
