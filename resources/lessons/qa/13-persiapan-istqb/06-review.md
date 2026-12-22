# Review: memeriksa bersama

**Intinya:** review adalah static testing yang dilakukan orang. Bentuknya dari santai sampai sangat resmi.

**Analogi:** meminta teman membaca surat lamaranmu itu santai. Sidang skripsi itu resmi: ada ketua, ada notulen, dan ada aturannya.

## Empat jenis review

| Jenis | Ciri khasnya |
|-------|--------------|
| Informal review | tanpa proses baku, tanpa dokumen wajib |
| Walkthrough | dipimpin oleh **pembuatnya** (author), bisa juga untuk mengajari |
| Technical review | peserta ahli teknis, dipimpin **moderator**, untuk mengambil keputusan teknis |
| Inspection | paling resmi, prosesnya lengkap, hasilnya diukur dengan angka |

Di inspection, pembuatnya **tidak boleh** menjadi pemimpin review atau pencatat.

## Lima langkah review

1. **Planning**: apa yang diperiksa dan kapan selesai.
2. **Review initiation**: semua peserta mendapat bahan dan tahu tugasnya.
3. **Individual review**: tiap orang membaca sendiri dan mencatat temuan.
4. **Communication and analysis**: temuan dibahas. Belum tentu semuanya defect.
5. **Fixing and reporting**: diperbaiki dan dilaporkan.

## Peran

| Peran | Tugasnya |
|-------|----------|
| Manager | memutuskan apa yang direview, menyediakan orang dan waktu |
| Author | membuat dan memperbaiki dokumennya |
| Moderator | menjaga rapat berjalan lancar dan aman untuk bicara |
| Scribe | mencatat temuan dan keputusan |
| Reviewer | memeriksa |
| Review leader | bertanggung jawab atas seluruh review: siapa, kapan, di mana |

## Supaya berhasil

Periksa sedikit demi sedikit, beri waktu untuk persiapan, dan jangan pernah memakai review untuk menilai orangnya.

## Static dan dynamic saling melengkapi

Static testing menemukan **defect** secara langsung, misalnya kode yang tidak pernah bisa dijalankan. Dynamic testing memunculkan **failure**, lalu penyebabnya masih harus dicari. Selain review oleh orang, ada **static analysis**, yaitu pemeriksaan oleh alat.

## Coba sendiri

[Latihan: Jenis dan peran review](/exercises/qa13_06_review)
