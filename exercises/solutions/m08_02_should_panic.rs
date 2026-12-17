fn bagi_rata(total: u32, orang: u32) -> u32 {
    if orang == 0 {
        panic!("jumlah orang tidak boleh 0");
    }
    total / orang
}
