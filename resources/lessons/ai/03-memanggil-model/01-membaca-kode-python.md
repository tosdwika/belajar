# Python secukupnya

**Intinya:** kebanyakan contoh AI ditulis dengan Python. Kamu cukup bisa membaca enam hal ini untuk mengikuti materi.

**Analogi:** membaca resep. Kamu belum harus jadi koki untuk tahu arti "rebus 5 menit".

```python
# 1. Variabel: menyimpan nilai
nama = "Kopi Gayo"
harga = 50000

# 2. List: daftar
produk = ["Kopi", "Teh", "Gula"]

# 3. Dictionary: pasangan nama dan isi
pesan = {"role": "user", "content": "Halo"}
print(pesan["content"])      # Halo

# 4. Fungsi: resep yang bisa dipakai ulang
def total(harga, jumlah):
    return harga * jumlah

# 5. Kalau dan perulangan
for p in produk:
    if p == "Kopi":
        print("Ada kopi")

# 6. Menyisipkan nilai ke teks
print(f"Harga {nama} adalah {harga}")
```

Yang perlu diperhatikan:

- Baris yang menjorok ke dalam adalah isi dari baris di atasnya.
- Urutan list dimulai dari **0**. `produk[0]` adalah `Kopi`.
- `#` adalah catatan, tidak dijalankan.

Kalau ingin jadi AI engineer, lanjutkan belajar Python sampai nyaman membuat program kecil. Kebanyakan contoh dan library AI memakai bahasa ini.

## Coba sendiri

[Latihan: Baca kode Python](/exercises/ai03_01_baca_python)
