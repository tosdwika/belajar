# LLM menebak kata berikutnya

**Intinya:** LLM membuat jawaban sedikit demi sedikit. Setiap kali, ia menebak potongan kata apa yang paling cocok muncul berikutnya.

**Analogi:** fitur saran kata di keyboard HP. Kamu mengetik "selamat", lalu muncul saran "pagi", "ulang", "siang". LLM melakukan hal yang mirip, tapi jauh lebih pintar karena belajar dari teks yang sangat banyak.

## Contoh

Teks: `Ibu kota Jawa Barat adalah`

| Tebakan | Peluang (contoh) |
|---------|------------------|
| Bandung | 92% |
| kota | 3% |
| Jakarta | 1% |

Model memilih satu, menempelkannya ke teks, lalu menebak lagi. Begitu terus sampai selesai.

## Bagaimana model belajar

1. **Pre-training**: membaca teks yang sangat banyak dan berlatih menebak potongan berikutnya. Hasilnya pandai melanjutkan teks.
2. **Post-training**: dilatih lagi dengan contoh tanya jawab dan penilaian, supaya mau mengikuti perintah dan lebih aman.

Di dalam LLM modern biasanya ada rancangan bernama **transformer**. Bagian pentingnya disebut **attention**, yaitu cara model melihat kata mana yang saling berhubungan. Di kalimat "Budi mengambil kopi karena **dia** haus", attention membantu model menghubungkan "dia" dengan "Budi".

## Yang perlu diingat

- Model tidak membuka buku saat menjawab. Ia memakai pola dari masa latihannya.
- Pengetahuannya berhenti di tanggal tertentu, disebut **knowledge cutoff**. Ia tidak tahu harga kopi di tokomu hari ini, kecuali kamu memberitahunya.

## Coba sendiri

[Latihan: Benar atau salah tentang LLM](/exercises/ai01_01_menebak_kata)
