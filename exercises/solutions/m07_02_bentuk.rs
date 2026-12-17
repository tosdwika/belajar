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

impl Bentuk for Lingkaran {
    fn luas(&self) -> f64 {
        std::f64::consts::PI * self.jari_jari * self.jari_jari
    }
}

fn total_luas(a: &impl Bentuk, b: &impl Bentuk) -> f64 {
    a.luas() + b.luas()
}
