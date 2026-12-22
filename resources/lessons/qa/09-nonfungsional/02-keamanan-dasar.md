# Dasar mengetes keamanan

**Intinya:** kamu memeriksa apakah orang bisa melihat atau mengubah sesuatu yang bukan haknya.

**Analogi:** satpam yang berkeliling mencoba setiap gagang pintu. Ia tidak membobol, hanya memastikan semuanya terkunci.

## Dua kata yang mirip

- **Autentikasi**: siapa kamu? Contohnya login.
- **Otorisasi**: apa yang boleh kamu lakukan? Contohnya hanya admin yang boleh menghapus produk.

## Cek sederhana untuk QA

| Cek | Yang seharusnya |
|-----|-----------------|
| Buka `/pesanan/1052`, lalu ganti menjadi `/pesanan/1053` milik orang lain | ditolak |
| Buka halaman admin sebagai pelanggan | ditolak |
| Logout, lalu tekan Back | data pribadi tidak bisa dipakai lagi |
| Isi nama dengan `<b>halo</b>` | tampil sebagai tulisan biasa, tidak menjadi tebal |
| Isi pencarian dengan tanda kutip `'` | tidak muncul error database |
| Salah password berkali-kali | dibatasi |
| Pesan saat login gagal | tidak membocorkan email mana yang terdaftar |

Cek pertama menangkap bug yang disebut **IDOR**: server lupa memeriksa siapa pemilik datanya. Cek nama menangkap tanda awal **XSS**, dan cek kutip menangkap tanda awal **SQL injection**.

Daftar risiko yang paling terkenal bernama **OWASP Top 10**. Bacaan lanjutannya ada di owasp.org.

## Aturan yang tidak boleh dilanggar

Lakukan hanya di aplikasi milik timmu, di tempat test, dan dengan izin. Mencobanya di situs orang lain bisa melanggar hukum, walaupun niatmu baik.

## Coba sendiri

[Latihan: Celah yang mana?](/exercises/qa09_02_celah_keamanan)
