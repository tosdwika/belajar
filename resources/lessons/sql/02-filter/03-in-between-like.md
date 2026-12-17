# IN, BETWEEN, dan LIKE

**Intinya:** tiga jalan pintas untuk syarat yang sering dipakai: daftar pilihan (`IN`), rentang (`BETWEEN`), dan pola teks (`LIKE`).

## IN: salah satu dari daftar

```sql
SELECT nama, kota
FROM pelanggan
WHERE kota IN ('Bandung', 'Surabaya');
```

Lebih pendek daripada `kota = 'Bandung' OR kota = 'Surabaya'`.

## BETWEEN: di antara dua nilai

```sql
SELECT nama, harga
FROM produk
WHERE harga BETWEEN 20000 AND 50000;
```

Batas bawah dan batas atas ikut masuk. Jadi sama dengan `harga >= 20000 AND harga <= 50000`.

## LIKE: mencari pola teks

**Analogi:** `%` itu seperti kartu joker. Ia boleh diganti teks apa saja, bahkan kosong.

| Pola | Cocok dengan |
|------|--------------|
| `'Kopi%'` | teks yang diawali "Kopi" |
| `'%250g'` | teks yang diakhiri "250g" |
| `'%Kopi%'` | teks yang mengandung "Kopi" di mana saja |
| `'_ati'` | `_` mewakili tepat satu huruf, misalnya "Wati" |

```sql
SELECT nama
FROM produk
WHERE nama LIKE 'Kopi%';
```

Di SQLite dan MySQL, `LIKE` tidak membedakan huruf besar dan kecil, jadi `'kopi%'` juga cocok. Di PostgreSQL berbeda: pakai `ILIKE` kalau tidak mau membedakannya.

## NOT IN, NOT BETWEEN, NOT LIKE

Ketiganya bisa dibalik dengan `NOT`: `WHERE kota NOT IN ('Jakarta')`.

## Coba sendiri

[Latihan: Semua yang berbau kopi](/exercises/sql02_03_semua_kopi)
