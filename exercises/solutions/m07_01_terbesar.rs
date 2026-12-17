fn terbesar<T: PartialOrd + Copy>(daftar: &[T]) -> T {
    let mut paling = daftar[0];
    for &item in daftar {
        if item > paling {
            paling = item;
        }
    }
    paling
}
