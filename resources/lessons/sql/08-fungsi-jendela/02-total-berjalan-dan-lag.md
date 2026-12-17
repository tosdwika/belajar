# Total berjalan dan LAG

**Intinya:** `SUM(...) OVER (ORDER BY ...)` membuat total yang terus bertambah dari baris ke baris. `LAG` mengambil nilai dari baris sebelumnya.

**Analogi:** buku tabungan. Setiap baris berisi setoran, dan kolom saldo terus bertambah. Untuk tahu naik atau turun dibanding bulan lalu, kamu melihat baris di atasnya.

Misalkan sudah ada hasil omzet per bulan di `WITH` bernama `per_bulan`:

```sql
WITH per_bulan AS (
    SELECT strftime('%Y-%m', p.tanggal) AS bulan,
           SUM(d.jumlah * d.harga_satuan) AS omzet
    FROM pesanan p
    JOIN detail_pesanan d ON d.pesanan_id = p.id
    WHERE p.status <> 'batal'
    GROUP BY bulan
)
SELECT bulan,
       omzet,
       SUM(omzet) OVER (ORDER BY bulan) AS omzet_berjalan,
       LAG(omzet) OVER (ORDER BY bulan) AS omzet_bulan_lalu
FROM per_bulan;
```

| bulan | omzet | omzet_berjalan | omzet_bulan_lalu |
|-------|-------|----------------|------------------|
| 2025-07 | 593000 | 593000 | NULL |
| 2025-08 | 313000 | 906000 | 593000 |
| 2025-09 | 226000 | 1132000 | 313000 |

- `omzet_berjalan` adalah total dari bulan pertama sampai bulan itu.
- `omzet_bulan_lalu` untuk Juli kosong, karena tidak ada bulan sebelumnya.
- `LEAD` adalah kebalikan `LAG`: mengambil nilai dari baris **sesudahnya**.

Untuk menghitung selisih dengan bulan lalu: `omzet - LAG(omzet) OVER (ORDER BY bulan)`.

## Di Excel ini seperti...

Kolom saldo dengan rumus `=C2+B3` yang ditarik ke bawah, dan rumus `=B3-B2` untuk selisih dengan baris di atasnya.

## Coba sendiri

[Latihan: Omzet berjalan](/exercises/sql08_02_omzet_berjalan)
