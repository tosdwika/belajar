# Mengetes aplikasi yang sudah dipakai

**Intinya:** setelah rilis, aplikasi tetap berubah. Mengetes perubahan pada aplikasi yang sudah dipakai disebut maintenance testing.

**Analogi:** merenovasi rumah yang masih dihuni. Dapur baru harus jadi, dan penghuninya tetap harus bisa mandi.

## Tiga pemicunya

| Pemicu | Contoh | Yang dites |
|--------|--------|------------|
| Modifikasi | fitur baru, perbaikan bug, hotfix | perubahannya dan regression |
| Migrasi atau upgrade | pindah server, ganti versi database | semua tetap jalan, data pindah utuh |
| Pensiun (retirement) | aplikasi lama dimatikan | data lama tersimpan dan bisa diambil lagi |

**Hotfix** adalah perbaikan mendadak untuk masalah yang tidak bisa menunggu.

## Impact analysis

Sebelum mengubah, tanyakan: "Kalau bagian ini diubah, bagian mana lagi yang ikut kena?" Jawabannya menentukan seberapa luas regression-nya.

Luasnya test tergantung tiga hal:

1. seberapa berisiko perubahannya
2. seberapa besar aplikasinya
3. seberapa besar perubahannya

## Coba sendiri

[Latihan: Apa pemicunya?](/exercises/qa13_05_maintenance)
