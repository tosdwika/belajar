# Streaming dan riwayat obrolan

**Intinya:** streaming menampilkan jawaban sedikit demi sedikit. Riwayat obrolan harus dikirim ulang oleh aplikasimu.

## Streaming

**Analogi:** air keran. Kamu bisa langsung memakai airnya, tidak perlu menunggu ember penuh.

Dua ukuran waktu yang dipakai:

| Ukuran | Artinya |
|--------|---------|
| Time to first token (TTFT) | berapa lama sampai kata pertama muncul |
| Total waktu | berapa lama sampai jawaban selesai |

Streaming tidak membuat total waktunya lebih cepat. Pengguna hanya tidak menatap layar kosong.

Kalau jawabannya harus diperiksa dulu, misalnya berupa JSON, tunggu sampai lengkap.

## Riwayat

Model tidak ingat apa-apa. Untuk pesan ketiga, aplikasimu mengirim pesan pertama, jawaban pertama, pesan kedua, jawaban kedua, dan pesan ketiga.

Contoh: setiap pesan dan setiap jawaban 100 token.

| Giliran | Token yang dikirim |
|---------|--------------------|
| 1 | 100 |
| 2 | 300 |
| 3 | 500 |

Makin panjang obrolan, makin banyak yang dikirim. Cara menghematnya ada di modul 7.

## Coba sendiri

[Latihan: Hitung riwayat](/exercises/ai03_05_riwayat)
