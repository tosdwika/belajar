# Bekerja dengan banyak agent

**Intinya:** beberapa agent bisa berbagi tugas. Tapi mulailah dari satu, karena banyak agent berarti lebih mahal dan lebih sulit diperiksa.

**Analogi:** dapur besar. Ada yang memotong, ada yang memasak, ada yang mengatur. Untuk membuat satu mi instan, satu orang cukup.

## Pola yang sering dipakai

| Pola | Cara kerjanya |
|------|---------------|
| Berurutan | hasil A dipakai B |
| Bersamaan (parallel) | A, B, dan C mengerjakan bagian berbeda, lalu digabung |
| Pengatur dan pekerja | satu agent membagi tugas ke agent lain |
| Penulis dan pemeriksa | satu membuat, satu mengkritik |

## Kapan masuk akal

- Tugasnya bisa dipecah dan dikerjakan bersamaan.
- Setiap bagian butuh alat atau dokumen yang berbeda.
- Satu context sudah terlalu penuh.

## Yang sering salah

- Pesan antar agent tidak lengkap, sehingga ada hal penting yang hilang.
- Dua agent mengubah hal yang sama.
- Tidak jelas siapa yang memutuskan.

Coba satu agent dulu, ukur hasilnya, dan tambah hanya kalau angkanya memang membaik.

## Coba sendiri

[Latihan: Pilih polanya](/exercises/ai08_05_banyak_agent)
