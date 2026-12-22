# Tujuh aktivitas, testware, dan traceability

**Intinya:** setiap aktivitas testing menghasilkan sesuatu, disebut **testware**. Traceability menghubungkan semuanya, dari kebutuhan sampai bug.

## Aktivitas dan hasilnya

| Aktivitas | Pertanyaannya | Contoh testware |
|-----------|---------------|-----------------|
| Planning | tujuannya apa, caranya bagaimana? | rencana test, daftar risiko |
| Monitoring dan control | sesuai rencana? perlu diubah? | laporan kemajuan |
| Analysis | **apa** yang dites? | test condition (hal yang perlu diperiksa) |
| Design | **bagaimana** mengetesnya? | test case, charter |
| Implementation | semua sudah siap? | data test, script, jadwal |
| Execution | hasilnya apa? | catatan hasil, laporan bug |
| Completion | apa pelajarannya? | laporan akhir |

Aktivitas ini sering berjalan berulang atau bersamaan. Di modul 1, versi sederhananya kamu kenal sebagai STLC.

## Traceability

**Analogi:** struk belanja yang ditempel di setiap barang. Kamu tahu barang ini dari toko mana, dan barang mana yang belum dibeli.

| Kebutuhan | Test case | Hasil |
|-----------|-----------|-------|
| K1 login | T1, T2 | Pass, Pass |
| K2 kupon | T3 | Fail |
| K3 ongkir | | |

Dari tabel ini langsung terlihat:

- **K3 belum punya test** sama sekali.
- Kalau aturan kupon berubah, **T3** yang harus diperiksa lagi.
- Kebutuhan yang sudah punya test: 2 dari 3, atau sekitar 67%.

## Coba sendiri

[Latihan: Baca tabel traceability](/exercises/qa13_03_traceability)
