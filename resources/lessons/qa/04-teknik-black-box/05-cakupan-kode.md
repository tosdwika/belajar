# Sedikit white box: cakupan kode

**Intinya:** coverage menunjukkan berapa persen kode yang sudah dilewati oleh test. Kode yang belum pernah dilewati pasti belum pernah dites.

**Analogi:** kamu menyapu rumah lalu menandai ruangan yang sudah dimasuki. Ruangan tanpa tanda pasti belum disapu. Tapi ruangan bertanda belum tentu bersih.

## Dua ukuran yang umum

Lihat kode sederhana ini:

```text
harga = 50000
jika punya kupon:
    harga = harga - 10000
tampilkan harga
```

- **Statement coverage**: apakah setiap baris sudah dijalankan? Satu test **dengan kupon** sudah melewati semua baris, jadi 100%.
- **Branch coverage**: apakah setiap cabang sudah dilewati? Kata `jika` punya dua cabang: ya dan tidak. Kamu butuh dua test: **dengan** kupon dan **tanpa** kupon.

Setiap `jika` menambah dua cabang. Branch coverage lebih teliti daripada statement coverage.

## Jangan tertipu angka 100%

Coverage 100% hanya berarti semua kode pernah dijalankan. Test-nya bisa saja tidak memeriksa hasilnya. Coverage juga tidak tahu tentang fitur yang **lupa dibuat**.

## Coba sendiri

[Latihan: Hitung cabang](/exercises/qa04_05_hitung_cabang)
