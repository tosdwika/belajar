# Lapis 2: studi kasus tiket eskalasi

**Intinya:** satu masalah nyata, waktu 90 menit, dan hasilnya harus bisa dipertanggungjawabkan.
Ini lapis dengan poin terbesar, karena di sinilah terlihat cara kerjamu.

**Analogi:** seperti diminta menolong tim yang kewalahan. Bukan jawaban paling canggih yang dicari,
tetapi keputusan yang masuk akal dengan bahan seadanya.

## Masalahnya

Tim support hanya sanggup meninjau 20% tiket masuk secara manual. Buat sistem yang memilih tiket
mana yang ditinjau duluan, supaya sebanyak mungkin calon eskalasi tertangkap.

## Batasannya

- Skor harus keluar kurang dari satu detik setelah tiket dibuat.
- Tidak ada GPU, dan isi tiket memuat data pelanggan.
- Yang merawat sistem nanti satu engineer backend.

## Datanya

Dua berkas: tiket lama yang sudah punya kolom `eskalasi` (untuk melatih), dan tiket terbaru tanpa
kolom itu (untuk diprediksi). Kolomnya meliputi `kanal`, `paket`, `isi`, `kontak_7hari`,
`lama_selesai_jam`, dan `eskalasi`.

Satu kolom sengaja dibiarkan ada meskipun menjebak. Bagian dari penilaian adalah menyadari kolom
mana yang tidak boleh dipakai, dan bisa menjelaskan alasannya.

## Saran pembagian waktu

| Menit | Kegiatan |
|-------|----------|
| 15 | Eksplorasi data |
| 15 | Baseline sederhana |
| 30 | Model dan evaluasi |
| 15 | Rancangan produksi |
| 15 | Menyusun presentasi |

## Yang dikumpulkan

1. `prediksi.csv` dengan kolom `tiket_id,skor`.
2. Penjelasan pembersihan data, pembagian data, baseline, model, dan evaluasinya.
3. Rancangan singkat cara sistem jalan di produksi.
4. Presentasi 10 menit untuk manajer support yang tidak paham machine learning.

Recall dan PR-AUC tampil sebagai informasi, bukan poin. Di data seperti ini aturan sederhana bisa
menyamai model, jadi yang dinilai adalah alasanmu memilih satu cara.

## Coba sendiri

[Latihan: Kapasitas tinjauan](/exercises/ai15_03_kapasitas_tinjauan)
