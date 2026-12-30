# Lapis 1: Python dan data

**Intinya:** lapis pertama menguji hal yang paling sering dipakai sehari-hari: merapikan data,
memotong teks, mencari yang paling mirip, dan melihat kesalahan pada kode orang lain.

**Analogi:** seperti tes menulis cepat. Soalnya pendek, tetapi setiap detail kecil dinilai: nama
kolom, huruf besar-kecil, dan nilai kosong.

## Tiga fungsi

| Soal | Yang diminta | Jebakannya |
|------|--------------|------------|
| Rapikan data tiket | Satu baris per kanal: jumlah tiket, yang masih terbuka, median jam penyelesaian | Nama kanal ditulis huruf kecil, dan data masukan tidak boleh berubah |
| Potong teks untuk RAG | `potong(teks, ukuran, overlap)` tanpa library | Masukan yang tidak masuk akal harus memunculkan `ValueError` |
| Cari dokumen termirip | `top_k(q, D, k)` dengan NumPy, tanpa loop per dokumen | Skor cosine harus diurutkan dari yang tertinggi |

Soal memotong teks menyebut kolom dan error-nya secara eksplisit supaya penilaiannya adil. Baca
kalimatnya sampai habis sebelum menulis kode.

## Satu kode yang salah

Rekan kerjamu melapor: "akurasi 95%, siap produksi". Kodenya membagi data acak, memakai seluruh
data uji untuk memilih nilai `C`, dan menyertakan satu kolom yang baru ada setelah tiket selesai.
Tugasmu: temukan minimal empat masalah, lalu urutkan dari yang paling berbahaya dan jelaskan
kenapa yang nomor satu paling berbahaya.

## Coba sendiri

[Latihan: Kasus tepi potong teks](/exercises/ai15_02_kasus_tepi_potong)
