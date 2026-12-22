# Bagian-bagian prompt

**Intinya:** prompt adalah pesan yang kamu kirim ke model. Prompt yang jelas menyebut peran, tugas, konteks, format, dan batasan.

**Analogi:** menitip belanja. "Beli sayur" bisa pulang membawa apa saja. "Beli bayam 2 ikat, yang segar, maksimal Rp10.000" hasilnya sesuai.

| Bagian | Pertanyaannya | Contoh |
|--------|---------------|--------|
| Peran | kamu siapa? | Kamu asisten Toko Sinau. |
| Tugas | harus apa? | Jawab pertanyaan pelanggan. |
| Konteks | apa yang perlu diketahui? | Ongkir gratis di atas Rp200.000. |
| Format | bentuknya bagaimana? | Maksimal 3 kalimat. |
| Batasan | apa yang tidak boleh? | Kalau tidak ada di konteks, bilang tidak tahu. |

## Sebelum dan sesudah

Kabur:

```text
Buat deskripsi kopi.
```

Jelas:

```text
Tulis deskripsi produk untuk Kopi Gayo 250 gram.
Pembacanya orang yang baru mulai menyeduh kopi di rumah.
Panjangnya 2 kalimat. Jangan menyebut manfaat kesehatan.
```

Tidak semua prompt butuh kelima bagian. Pakai yang membantu.

## Tips

- Tulis apa yang **harus** dilakukan, tidak hanya yang dilarang.
- Jelaskan alasannya. "Maksimal 2 kalimat, karena dibaca di layar HP" lebih mudah diikuti.
- Tes sederhana: kalau teman yang tidak tahu apa-apa bingung membaca prompt-mu, model mungkin juga bingung.

## Coba sendiri

[Latihan: Tulis prompt lengkap](/exercises/ai02_01_anatomi_prompt)
