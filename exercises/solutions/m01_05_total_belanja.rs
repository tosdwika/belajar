fn total_belanja(harga: [u32; 4]) -> u32 {
    let mut total = 0;
    for h in harga {
        total += h;
    }
    if total >= 100_000 {
        total -= 10_000;
    }
    total
}
