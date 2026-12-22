# Jawaban terstruktur (JSON)

**Intinya:** kalau jawabannya dibaca oleh kode, minta bentuk yang pasti, yaitu JSON. Lalu periksa isinya sebelum dipakai.

**Analogi:** formulir. Lebih mudah diproses daripada surat panjang, karena nama dan tanggal selalu ada di kotaknya.

Pelanggan menulis: "Kopinya enak, tapi datangnya telat 3 hari." Kamu ingin hasil ini:

```json
{"topik": "PENGIRIMAN", "rating": 3, "perlu_dibalas": true}
```

## Schema

**Schema** adalah gambaran bentuk yang kamu minta: nama kolomnya, dan jenis isinya.

```json
{
  "type": "object",
  "properties": {
    "topik": {"type": "string"},
    "rating": {"type": "integer"},
    "perlu_dibalas": {"type": "boolean"}
  },
  "required": ["topik", "rating", "perlu_dibalas"]
}
```

Banyak layanan bisa menerima schema ini, sehingga bentuk jawabannya mengikuti. Fitur ini sering disebut **structured output**.

## Bentuk benar belum tentu isi benar

Model bisa memberi JSON yang rapi dengan `rating` 9, padahal seharusnya 1 sampai 5. Jadi tetap periksa:

1. Apakah JSON-nya bisa dibaca?
2. Apakah semua kolom ada?
3. Apakah nilainya masuk akal?

Kalau tidak lolos, minta ulang atau serahkan ke manusia.

## Coba sendiri

[Latihan: Penjaga JSON](/exercises/ai03_03_penjaga_json)
