# Memberi model alat (tool calling)

**Intinya:** model tidak menjalankan apa pun sendiri. Ia **meminta** aplikasimu menjalankan sebuah fungsi, lalu memakai hasilnya.

**Analogi:** kepala koki dan asisten. Kepala koki berkata "ambilkan garam". Yang berjalan ke rak adalah asisten.

## Urutannya

1. Kamu memberi tahu model alat apa saja yang ada.
2. Pelanggan bertanya: "Pesanan 1024 sampai mana?"
3. Model meminta: `cek_pesanan` dengan isian `nomor = 1024`.
4. **Aplikasimu** menjalankan fungsi itu.
5. Hasilnya dikirim ke model: "sedang di Bandung".
6. Model menjawab: "Pesananmu sedang di Bandung."

## Menjelaskan alat

```json
{
  "name": "cek_pesanan",
  "description": "Melihat posisi pesanan. Pakai kalau pelanggan menyebut nomor pesanan.",
  "parameters": {
    "type": "object",
    "properties": {
      "nomor": {"type": "integer", "description": "Nomor pesanan, misalnya 1024"}
    },
    "required": ["nomor"]
  }
}
```

Model memilih alat dari nama dan penjelasannya. Penjelasan yang kabur membuat model salah pilih. Sebutkan **kapan** alat itu dipakai.

## Periksa isiannya

Isian dari model adalah masukan dari luar. Periksa seperti isian formulir: apakah nomornya angka, dan apakah pesanan itu memang milik pelanggan yang bertanya.

## Coba sendiri

[Latihan: Urutan tool calling](/exercises/ai08_01_tool_calling)
