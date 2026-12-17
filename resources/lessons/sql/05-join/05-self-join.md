# Self join: tabel bertemu dirinya sendiri

**Intinya:** satu tabel boleh di-JOIN dengan dirinya sendiri. Caranya, beri dua nama pendek yang berbeda.

**Analogi:** daftar karyawan yang juga mencatat siapa atasannya. Atasan itu juga karyawan, jadi ada di daftar yang sama. Kamu membuka daftar yang sama dua kali: sekali sebagai daftar karyawan, sekali sebagai daftar atasan.

```sql
SELECT k.nama AS karyawan,
       a.nama AS atasan
FROM karyawan k
JOIN karyawan a ON a.id = k.atasan_id;
```

| karyawan | atasan |
|----------|--------|
| Lina | Hendra |
| Tono | Lina |
| ... | ... |

`k` adalah karyawan, `a` adalah atasannya. Keduanya tabel yang sama.

Hendra tidak muncul, karena ia pemilik dan `atasan_id`-nya `NULL`. Supaya Hendra tetap tampil, ganti dengan `LEFT JOIN`.

## Coba sendiri

[Latihan: Karyawan dan atasannya](/exercises/sql05_04_karyawan_atasan)
