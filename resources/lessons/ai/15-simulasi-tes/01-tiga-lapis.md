# Tiga lapis, satu sesi

**Intinya:** tes AI engineer jarang berbentuk pilihan ganda. Yang diuji adalah cara kamu bekerja:
menulis kode, mengambil keputusan dengan data yang tidak rapi, lalu menjelaskan alasanmu.

**Analogi:** seperti ujian praktik memasak. Ada bahan yang disiapkan, waktu terbatas, dan juri yang
bertanya kenapa kamu memilih bumbu itu.

## Susunan tes

| Lapis | Isi | Waktu | Poin |
|-------|-----|-------|------|
| 1 | Python dan data: menulis tiga fungsi, membaca satu kode yang salah | 45 menit | 25 |
| 2 | Studi kasus tiket eskalasi: olah data, bangun model, susun rancangan | 90 menit | 45 |
| 3 | Diskusi sistem: diagnosis, rancangan RAG, adu trade off | 30 menit | 30 |

Total 165 menit dan 100 poin.

## Aturan mainnya

- Timer berhenti sendiri saat waktu lapis habis. Waktu dihitung di server, jadi menutup tab atau
  menyegarkan halaman tidak menambah waktumu.
- Boleh membuka dokumentasi resmi. Tidak boleh memakai asisten AI.
- Di lapis 1 dan 3, tulis alasanmu sambil mengerjakan. Jawaban singkat tanpa alasan kehilangan poin.
- Kamu boleh berhenti di antara lapis, tetapi tidak di tengah lapis.
- Kunci jawaban baru terbuka setelah ketiga lapis selesai.

## Yang dikumpulkan

Lapis 1 dan 3 hanya butuh jawaban tertulis. Lapis 2 butuh satu berkas `prediksi.csv` berisi kolom
`tiket_id,skor`: satu skor untuk tiap tiket, makin tinggi berarti makin perlu ditinjau.

## Menilai diri sendiri

Nilai akhir butuh juri, dan juri itu bisa berubah pikiran. Karena itu, sebelum menyerahkan tes,
nilai jawabanmu sendiri dulu dengan poin kunci yang tertulis di pelajaran terakhir. Cara ini juga
yang dipakai kalau kamu berlatih sendirian.

## Coba sendiri

[Latihan: Susun rencana tes](/exercises/ai15_01_rencana_tes)
