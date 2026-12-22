# Level test: dari kecil ke besar

**Intinya:** aplikasi dites bertingkat. Mulai dari potongan terkecil, lalu gabungannya, lalu seluruhnya.

**Analogi:** membuat mobil. Rem dites sendiri dulu. Lalu rem dipasang dengan pedal dan dites bersama. Lalu seluruh mobil dicoba jalan. Terakhir, pembeli mencoba sendiri dan memutuskan mau menerima atau tidak.

| Level | Yang dites | Biasanya oleh | Contoh Toko Sinau |
|-------|------------|---------------|-------------------|
| Unit test (component) | satu potongan kode | programmer | fungsi hitung diskon |
| Integration test | dua bagian atau lebih yang saling bicara | programmer dan QA | keranjang mengurangi stok di database |
| System test | seluruh aplikasi | QA | pilih barang sampai pesanan selesai |
| Acceptance test (UAT) | apakah sesuai kebutuhan pengguna | pengguna atau klien | admin toko mencoba dan menyetujui |

Integration test sering dipecah dua: **component integration** (antar bagian di dalam aplikasi) dan **system integration** (aplikasimu dengan sistem luar, misalnya bank).

Acceptance test juga punya bentuk lain. **Alpha** dicoba calon pengguna di tempat pembuatnya. **Beta** dicoba pengguna di tempat mereka sendiri.

## Kenapa tidak langsung tes semuanya saja?

Kalau mobil jadi tidak bisa berhenti, kamu tidak tahu yang rusak rem, pedal, atau kabelnya. Kalau rem sudah dites sendiri, kamu bisa mencoret satu kemungkinan. Semakin kecil yang dites, semakin mudah mencari letak masalahnya.

Tapi test kecil saja tidak cukup. Rem bagus dan pedal bagus belum tentu cocok saat dipasang.

## Coba sendiri

[Latihan: Level test yang mana?](/exercises/qa01_03_level_test)
