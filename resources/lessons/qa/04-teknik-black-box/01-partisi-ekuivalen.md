# Partisi ekuivalen: cukup satu wakil

**Intinya:** kelompokkan data yang diperlakukan sama oleh aplikasi, lalu tes satu wakil dari tiap kelompok.

**Analogi:** untuk tahu rasa sepanci sup, kamu mencicipi satu sendok. Tidak perlu menghabiskan sepanci. Tapi kalau ada tiga panci berbeda, kamu perlu tiga sendok.

## Contoh

Ongkos kirim Toko Sinau berdasarkan berat paket:

| Berat | Ongkir |
|-------|--------|
| 1 sampai 5 kg | murah |
| 6 sampai 20 kg | sedang |
| di atas 20 kg | ditolak |
| 0 atau kurang | ditolak |

Ada empat kelompok (partisi). Jadi cukup empat test: 3 kg, 10 kg, 30 kg, dan -1 kg.

Mengetes 2, 3, dan 4 kg sekaligus hampir tidak menambah informasi, karena ketiganya melewati jalur yang sama.

## Jangan lupa kelompok yang salah

Partisi ada dua macam:

- **Valid**: data yang seharusnya diterima.
- **Tidak valid**: data yang seharusnya ditolak, seperti berat minus.

Setiap kelompok yang tidak valid dites sendiri-sendiri, supaya kamu tahu penolakan yang mana yang bekerja.

## Coba sendiri

[Latihan: Harga tiket menurut umur](/exercises/qa04_01_tiket_umur)
