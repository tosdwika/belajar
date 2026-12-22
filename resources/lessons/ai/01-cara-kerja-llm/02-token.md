# Token: potongan kata

**Intinya:** LLM tidak membaca huruf atau kata utuh. Ia membaca **token**, yaitu potongan teks. Biaya dan batas panjang dihitung dari token.

**Analogi:** balok mainan. Kata pendek mungkin satu balok. Kata panjang disusun dari beberapa balok.

Contoh pemotongan (tiap model bisa berbeda):

```text
Saya suka kopi     ->  Saya | suka | kopi          = 3 token
mempertanggungjawabkan  ->  memper | tang | gung | jawab | kan  = 5 token
```

## Kenapa penting

- **Biaya**: layanan AI biasanya menagih per token.
- **Batas**: setiap model punya jumlah token maksimal.
- **Kecepatan**: jawaban panjang butuh waktu lebih lama.

Teks bahasa Indonesia sering butuh lebih banyak token daripada bahasa Inggris dengan arti yang sama. Jadi jangan menebak. Hitung memakai alat penghitung token milik model yang kamu pakai.

## Akibat yang lucu

Karena yang dilihat potongan, model kadang salah menghitung huruf dalam sebuah kata. Untuk tugas seperti itu, pakai kode biasa.

## Coba sendiri

[Latihan: Hitung token](/exercises/ai01_02_token)
