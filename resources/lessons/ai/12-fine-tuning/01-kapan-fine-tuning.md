# Kapan perlu fine-tuning

**Intinya:** fine-tuning adalah melatih lagi model yang sudah jadi dengan contoh milikmu. Lakukan setelah prompt dan RAG sudah dicoba.

**Analogi:** karyawan yang sudah pintar mengikuti pelatihan gaya melayani di tokomu. Kamu tidak mengajarinya membaca dari awal.

## Pilih obat yang tepat

| Masalah | Coba ini |
|---------|----------|
| Model tidak tahu data tokomu | RAG |
| Perintahnya belum jelas | perbaiki prompt |
| Gaya atau formatnya terus meleset walaupun sudah diberi contoh | fine-tuning |
| Prompt-nya sangat panjang dan dipakai jutaan kali | fine-tuning model kecil |

Cara mengingatnya: **RAG untuk pengetahuan, fine-tuning untuk kebiasaan.**

## Ruginya

- Butuh contoh yang bagus, sering ratusan atau lebih.
- Butuh biaya dan keahlian.
- Saat muncul model baru yang lebih bagus, kamu mungkin harus mengulang.

## LoRA

Melatih semua parameter itu berat. **LoRA** membiarkan model aslinya tetap, dan hanya melatih tambahan kecil. Seperti menempelkan catatan di buku, tanpa mencetak ulang bukunya.

## Distillation

Model besar membuat banyak contoh jawaban, lalu model kecil belajar dari contoh itu. Periksa dulu aturan penyedianya, karena ada yang melarang hasil modelnya dipakai untuk melatih model lain.

## Coba sendiri

[Latihan: Prompt, RAG, atau fine-tuning?](/exercises/ai12_01_kapan_fine_tuning)
