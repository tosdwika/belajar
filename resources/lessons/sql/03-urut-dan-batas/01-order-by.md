# ORDER BY: mengurutkan hasil

**Intinya:** tanpa `ORDER BY`, urutan hasil tidak dijamin. Kalau urutannya penting, selalu tulis `ORDER BY`.

**Analogi:** seperti tombol Sort di Excel. A ke Z, atau Z ke A.

```sql
SELECT nama, harga
FROM produk
ORDER BY harga;
```

Hasilnya dari yang termurah. Untuk dari yang termahal, tambahkan `DESC`:

```sql
SELECT nama, harga
FROM produk
ORDER BY harga DESC;
```

- `ASC` artinya kecil ke besar (A ke Z). Ini bawaannya, jadi boleh tidak ditulis.
- `DESC` artinya besar ke kecil (Z ke A).

## Urut berdasarkan beberapa kolom

```sql
SELECT nama, kategori, harga
FROM produk
ORDER BY kategori, harga DESC;
```

Diurutkan per kategori dulu (A ke Z). Di dalam kategori yang sama, diurutkan dari harga termahal.

## Letaknya paling bawah

Urutan penulisan: `SELECT`, `FROM`, `WHERE`, lalu `ORDER BY`.

```sql
SELECT nama, harga
FROM produk
WHERE kategori = 'Camilan'
ORDER BY harga;
```

## Coba sendiri

[Latihan: Yang termahal dulu](/exercises/sql03_01_termahal_dulu)

## Kalau error

```text
near "ORDER": syntax error
```

Biasanya `ORDER BY` ditulis sebelum `WHERE`. Pindahkan ke paling bawah.
