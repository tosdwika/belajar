# Mengetes API dengan Postman

**Intinya:** alat seperti Postman membantumu mengirim permintaan ke API dan membaca jawabannya. Yang diperiksa bukan hanya kode statusnya.

## Bentuk permintaan

```text
POST /pesanan
Authorization: Bearer <token>
Content-Type: application/json

{
  "produk_id": 7,
  "jumlah": 2
}
```

- Baris pertama: method dan alamat.
- **Header**: keterangan tambahan. `Authorization` berisi token, semacam karcis bukti sudah login.
- **Body**: isi permintaan, ditulis dalam format **JSON**, yaitu pasangan nama dan nilai.

## Jawabannya

```json
{
  "id": 1052,
  "status": "baru",
  "total": 30000
}
```

## Yang diperiksa

1. **Kode status**: apakah 201?
2. **Isi**: apakah total = harga x jumlah?
3. **Bentuk**: apakah `total` berupa angka? Apakah ada kolom yang hilang?
4. **Akibatnya**: apakah pesanan benar-benar tersimpan? Apakah stok berkurang?
5. **Waktu**: apakah jawabannya cukup cepat?
6. **Kebocoran**: apakah ada data yang tidak seharusnya dikirim, misalnya password?

## Memeriksa otomatis di Postman

```javascript
pm.test("Pesanan dibuat", function () {
    pm.response.to.have.status(201);
    pm.expect(pm.response.json().total).to.eql(30000);
});
```

Artinya: "Statusnya harus 201, dan totalnya harus 30000."

## Teknikmu tetap terpakai

Partisi, nilai batas, dan tabel keputusan berlaku juga di sini. Bedanya, yang kamu isi adalah JSON, bukan kotak di layar.

## Coba sendiri

[Latihan: Berburu bug di API pesanan](/exercises/qa08_02_api_pesanan)
