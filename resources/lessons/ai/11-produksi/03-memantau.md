# Memantau aplikasi

**Intinya:** catat setiap langkah, supaya saat jawabannya aneh kamu bisa melihat bagian mana yang rusak.

**Analogi:** kotak hitam pesawat. Tanpa catatan, kamu hanya bisa menebak penyebabnya.

## Trace

**Trace** adalah catatan perjalanan satu pertanyaan:

| Langkah | Waktu | Catatan |
|---------|-------|---------|
| Pencarian | 0,3 detik | mengambil 5 potongan |
| Model | 4,1 detik | 2.300 token masuk, 180 keluar |
| Pagar keluar | 0,1 detik | lolos |

Dari sini terlihat bahwa yang lama adalah langkah model.

## Yang dipantau

- **Mutu**: nilai evaluasi dari contoh obrolan nyata.
- **Waktu**: TTFT dan p95.
- **Biaya**: token per hari.
- **Kegagalan**: berapa persen panggilan yang gagal.
- **Keamanan**: berapa kali pagar menahan pesan.

## Mutu bisa turun tanpa kodemu berubah

Pertanyaan pengguna berubah, dokumen menjadi usang, atau penyedia memperbarui modelnya. Perubahan pelan ini disebut **drift**. Kalau penyedia menyediakan versi model yang tetap, pakai itu, dan jalankan evaluasi secara berkala.

Pasang alarm untuk angka penting, dan tentukan siapa yang menerimanya.

## Coba sendiri

[Latihan: Baca trace](/exercises/ai11_03_baca_trace)
