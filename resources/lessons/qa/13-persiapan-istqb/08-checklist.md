# Checklist-based testing

**Intinya:** kamu mengetes memakai daftar pertanyaan. Lebih bebas daripada test case, lebih terarah daripada menjelajah.

**Analogi:** pilot yang sudah terbang ribuan jam tetap memakai daftar cek sebelum lepas landas, supaya tidak ada yang terlupa.

## Contoh checklist untuk form

- Apakah setiap kotak punya label?
- Apakah pesan error menjelaskan cara memperbaikinya?
- Apakah isian tetap ada setelah form ditolak?
- Apakah form bisa diisi tanpa mouse?

## Butir yang baik

- Berbentuk **pertanyaan** yang bisa dijawab langsung.
- Memeriksa **satu hal**.
- Berasal dari pengalaman, kebutuhan pengguna, atau bug yang pernah terjadi.

## Yang sebaiknya tidak dimasukkan

- Hal yang bisa dicek otomatis oleh alat.
- Hal yang terlalu umum, seperti "Apakah aplikasinya bagus?"
- Syarat mulai atau syarat selesai, karena tempatnya di rencana test.

## Rawat daftarnya

Lama-lama programmer belajar menghindari kesalahan yang sama, jadi sebagian butir tidak lagi berguna. Hapus yang usang, tambahkan bug parah yang baru, dan jaga supaya daftarnya tetap pendek.

Karena butirnya umum, dua tester bisa mencoba dengan cara berbeda. Akibatnya cakupannya bisa lebih luas, tapi lebih sulit diulang persis sama.

## Coba sendiri

[Latihan: Butir checklist yang baik](/exercises/qa13_08_checklist)
