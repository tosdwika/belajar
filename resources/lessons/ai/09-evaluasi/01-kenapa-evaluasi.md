# Kenapa harus diukur

**Intinya:** evaluasi (sering disebut **eval**) adalah ujian untuk aplikasi AI. Tanpa ujian, kamu hanya menebak apakah perubahanmu membuatnya lebih baik.

**Analogi:** menimbang badan saat diet. Merasa lebih kurus belum tentu benar. Timbangan memberi angka.

## Bedanya dengan test biasa

| Test kode biasa | Evaluasi AI |
|-----------------|-------------|
| hasilnya satu dan pasti | jawabannya bisa berbeda kata |
| lulus atau gagal | sering berupa nilai, misalnya 87% benar |
| target 100% | target disepakati sesuai risikonya |

## Membuat soal ujian

Kumpulan soal disebut **eval dataset**. Isinya pertanyaan dan jawaban yang diharapkan.

1. Ambil pertanyaan nyata dari pengguna, dan buang data pribadinya.
2. Masukkan yang mudah, yang sulit, dan yang aneh.
3. Masukkan pertanyaan yang **seharusnya ditolak**.
4. Setiap kali ada kesalahan baru, tambahkan sebagai soal.

Mulai dari 20 sampai 50 soal sudah berguna. Jangan menunggu sampai punya ribuan.

## Baca hasilnya dengan mata

Sebelum membuat angka yang rumit, baca 30 jawaban satu per satu dan catat jenis kesalahannya. Kegiatan ini disebut **error analysis**, dan sering memberi petunjuk paling berguna.

## Coba sendiri

[Latihan: Susun soal evaluasi](/exercises/ai09_01_soal_evaluasi)
