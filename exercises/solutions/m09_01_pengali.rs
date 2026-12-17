fn buat_pengali(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x * n
}
