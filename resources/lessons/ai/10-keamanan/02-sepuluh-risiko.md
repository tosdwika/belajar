# Sepuluh risiko dari OWASP

**Intinya:** OWASP adalah komunitas keamanan aplikasi. Mereka punya daftar sepuluh risiko utama untuk aplikasi yang memakai LLM. Daftar di bawah mengikuti edisi 2026.

**Analogi:** daftar periksa sebelum pergi jauh: rem, ban, lampu, bensin.

| No | Nama | Bahasa sederhananya |
|----|------|---------------------|
| 1 | Prompt Injection | model ditipu lewat tulisan |
| 2 | Sensitive Information Disclosure | data rahasia bocor lewat jawaban |
| 3 | Excessive Agency | AI diberi kuasa terlalu besar |
| 4 | Supply Chain | model, data, atau library dari luar ternyata bermasalah |
| 5 | Data and Model Poisoning | data latihan sengaja dirusak |
| 6 | Unbounded Consumption | pemakaian tanpa batas, tagihan meledak |
| 7 | Misinformation | jawaban salah yang dipercaya |
| 8 | Hidden Context Exposure | isi tersembunyi, seperti system prompt, ikut terlihat |
| 9 | Vector and Embedding Weaknesses | celah di penyimpanan embedding, misalnya data pelanggan tercampur |
| 10 | Improper Output Handling | keluaran model langsung dipakai tanpa diperiksa |

## Satu contoh yang sering terlewat

Nomor 10: model menulis kode HTML, lalu aplikasimu langsung menampilkannya. Kalau isinya skrip jahat, browser pelanggan akan menjalankannya. Perlakukan keluaran model seperti isian dari orang asing.

Daftar ini diperbarui dari waktu ke waktu. Versi terbarunya ada di genai.owasp.org.

## Coba sendiri

[Latihan: Cocokkan risikonya](/exercises/ai10_02_sepuluh_risiko)
