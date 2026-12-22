# Saat panggilan gagal

**Intinya:** panggilan ke model pasti pernah gagal. Aplikasimu harus tahu kapan mencoba lagi dan kapan berhenti.

**Analogi:** menelepon teman. Kalau sibuk, coba lagi nanti. Kalau nomornya salah, menelepon seratus kali pun percuma.

| Kode | Artinya | Yang dilakukan |
|------|---------|----------------|
| 200 | berhasil | pakai jawabannya |
| 400 | permintaanmu salah | perbaiki, jangan diulang |
| 401 | kunci API salah | perbaiki, jangan diulang |
| 429 | terlalu sering memanggil | tunggu, lalu ulangi |
| 500 | server sana bermasalah | tunggu, lalu ulangi |

## Menunggu makin lama

Tunggu 1 detik, lalu 2, lalu 4. Cara ini disebut **exponential backoff**. Tambahkan sedikit waktu acak, supaya semua pengguna tidak mencoba di detik yang sama.

## Jangan lupa batasnya

- Batasi jumlah percobaan, misalnya 3 kali.
- Pasang timeout, supaya pengguna tidak menunggu selamanya.
- Siapkan **fallback**, yaitu rencana cadangan: model lain, atau pesan "Asisten sedang sibuk, hubungi admin di sini".

## Coba sendiri

[Latihan: Ulangi atau menyerah?](/exercises/ai03_04_ulangi_atau_menyerah)
