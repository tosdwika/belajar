// # Luas lingkaran
//
// `Persegi` sudah punya kemampuan `Bentuk`, tapi `Lingkaran` belum.
//
// Tulis `impl Bentuk for Lingkaran`. Luas lingkaran = π × jari-jari × jari-jari. Nilai π ada di `std::f64::consts::PI`.

trait Bentuk {
    fn luas(&self) -> f64;
}

struct Persegi {
    sisi: f64,
}

struct Lingkaran {
    jari_jari: f64,
}

impl Bentuk for Persegi {
    fn luas(&self) -> f64 {
        self.sisi * self.sisi
    }
}

fn total_luas(a: &impl Bentuk, b: &impl Bentuk) -> f64 {
    a.luas() + b.luas()
}
