# AS dan hitungan

**Intinya:** kamu bisa menghitung langsung di `SELECT`, lalu memberi nama kolom hasilnya dengan `AS`.

**Analogi:** seperti menambah kolom baru di Excel berisi rumus `=B2*2`, lalu memberi judul kolomnya.

```sql
SELECT nama,
       harga,
       harga * 2 AS harga_dua_buah
FROM produk;
```

| nama | harga | harga_dua_buah |
|------|-------|----------------|
| Kopi Arabika 250g | 85000 | 170000 |
| ... | ... | ... |

Tanpa `AS`, judul kolomnya menjadi tulisan rumusnya: `harga * 2`. Kurang enak dibaca.

## Tanda hitung

| Tanda | Artinya | Contoh |
|-------|---------|--------|
| `+` | tambah | `stok + 10` |
| `-` | kurang | `harga - 5000` |
| `*` | kali | `harga * stok` |
| `/` | bagi | `harga / 2` |

Hati-hati dengan bagi: kalau kedua angkanya bulat, hasilnya ikut dibulatkan ke bawah. `7 / 2` hasilnya `3`, bukan `3.5`. Supaya ada komanya, tulis salah satunya dengan koma: `7 / 2.0`.

## Menyambung teks

Teks disambung dengan `||`:

```sql
SELECT nama || ' dari ' || kota AS keterangan
FROM pelanggan;
```

Hasilnya misalnya `Budi Santoso dari Jakarta`. Teks ditulis di antara tanda kutip satu `'...'`.

Di MySQL, menyambung teks memakai `CONCAT(nama, ' dari ', kota)`.

## Coba sendiri

[Latihan: Harga setelah diskon](/exercises/sql01_02_harga_diskon)

## Kalau error

Kalau hasil `/` tidak sesuai harapan, ingat aturan bagi angka bulat di atas.
