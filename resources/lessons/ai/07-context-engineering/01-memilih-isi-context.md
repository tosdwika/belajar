# Memilih isi context

**Intinya:** prompt engineering mengatur **kata-kata perintahnya**. Context engineering mengatur **semua yang dilihat model**: aturan, dokumen, riwayat, dan alat.

**Analogi:** menyiapkan rapat. Kamu membagikan tiga halaman yang penting, bukan seluruh isi lemari arsip.

## Isi context

| Isi | Pertanyaan untukmu |
|-----|--------------------|
| Aturan | apakah semuanya masih dipakai? |
| Dokumen | apakah ini menjawab pertanyaannya? |
| Riwayat | apakah pesan lama masih penting? |
| Daftar alat | apakah semua alat perlu untuk tugas ini? |

## Empat cara context menjadi rusak

- **Terlalu penuh**: hal penting tenggelam.
- **Ada yang salah**: satu kesalahan terus dipakai sebagai bahan.
- **Saling bertentangan**: dua aturan retur, satu lama dan satu baru.
- **Mengalihkan**: isi yang tidak berhubungan ikut memengaruhi jawaban.

## Urutan juga berpengaruh

Taruh bagian yang selalu sama di awal, misalnya aturan. Taruh yang berubah di akhir, misalnya pertanyaan. Banyak layanan punya **prompt caching**: bagian awal yang sama persis tidak diproses dari nol lagi, jadi lebih murah dan lebih cepat.

## Coba sendiri

[Latihan: Rapikan context](/exercises/ai07_01_isi_context)
