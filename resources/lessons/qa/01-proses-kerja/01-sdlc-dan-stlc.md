# SDLC dan STLC: urutan kerja

**Intinya:** SDLC adalah urutan membuat aplikasi. STLC adalah urutan mengetesnya.

**Analogi:** SDLC seperti membangun rumah: tanya kebutuhan, gambar denah, bangun, periksa, serah terima, rawat. STLC adalah daftar kerja si pemeriksa rumah.

## SDLC (Software Development Life Cycle)

1. **Kebutuhan**: apa yang diinginkan pengguna?
2. **Desain**: bentuknya seperti apa?
3. **Pembuatan kode**
4. **Testing**
5. **Rilis**: aplikasi dipakai pengguna.
6. **Perawatan**: memperbaiki dan menambah fitur.

## STLC (Software Testing Life Cycle)

1. **Analisis kebutuhan**: baca kebutuhan, tanyakan yang belum jelas.
2. **Rencana test**: siapa mengetes apa, kapan, pakai alat apa.
3. **Menulis test case**: daftar langkah yang akan dicoba.
4. **Menyiapkan lingkungan**: aplikasi versi test dan data contoh.
5. **Menjalankan test**: mencoba, mencatat hasil, melaporkan bug.
6. **Penutupan**: membuat ringkasan dan mencatat pelajaran.

Setiap perusahaan bisa memakai nama yang sedikit berbeda. Yang penting urutan berpikirnya.

## Shift left: mulai lebih awal

Perhatikan bahwa STLC dimulai dari **membaca kebutuhan**. QA tidak menunggu aplikasinya jadi. Kebiasaan ikut sejak awal ini disebut *shift left*, karena di gambar jadwal, kegiatan testing digeser ke kiri.

Contoh: di rapat awal kamu bertanya "Kalau stok habis, tombol Beli harus bagaimana?". Satu pertanyaan ini bisa mencegah satu bug, padahal belum ada kode sama sekali.

## Coba sendiri

[Latihan: Urutkan langkah testing](/exercises/qa01_01_urutan_stlc)
