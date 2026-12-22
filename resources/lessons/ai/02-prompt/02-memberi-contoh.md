# Memberi contoh: zero-shot dan few-shot

**Intinya:** kalau sulit menjelaskan dengan kata-kata, tunjukkan contohnya.

**Analogi:** mengajari melipat baju. Memperagakan sekali lebih cepat daripada menjelaskan sepuluh menit.

- **Zero-shot**: tanpa contoh.
- **Few-shot**: dengan beberapa contoh.

```text
Beri label pesan pelanggan: PENGIRIMAN, PEMBAYARAN, atau PRODUK.

Pesan: Paketku belum sampai.
Label: PENGIRIMAN

Pesan: Saldoku terpotong dua kali.
Label: PEMBAYARAN

Pesan: Kopinya masih ada?
Label:
```

Model akan meneruskan polanya: `PRODUK`.

## Memilih contoh yang baik

- Beragam. Kalau semua contoh tentang pengiriman, model cenderung menjawab pengiriman.
- Masukkan kasus yang membingungkan.
- Formatnya sama persis di setiap contoh.
- Jawabannya benar. Contoh yang salah akan ditiru juga.

Contoh memakan token, jadi mulai dari sedikit. Tambah kalau hasilnya belum bagus.

## Coba sendiri

[Latihan: Zero-shot atau few-shot?](/exercises/ai02_02_memberi_contoh)
