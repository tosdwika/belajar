# System prompt dan user prompt

**Intinya:** system prompt adalah aturan dari pembuat aplikasi. User prompt adalah pesan dari pengguna.

**Analogi:** pelayan restoran. Aturan dari pemilik restoran (system) berlaku sepanjang hari. Pesanan tamu (user) berganti-ganti.

```json
[
  {"role": "system", "content": "Kamu asisten Toko Sinau. Jawab maksimal 3 kalimat."},
  {"role": "user", "content": "Berapa lama pengiriman ke Medan?"},
  {"role": "assistant", "content": "Biasanya 3 sampai 5 hari kerja."},
  {"role": "user", "content": "Kalau ke Papua?"}
]
```

`role` memberi tahu siapa yang bicara. `assistant` adalah jawaban model sebelumnya.

## Pisahkan perintah dan data

Kalau kamu memasukkan dokumen ke prompt, beri batas yang jelas supaya model tahu mana perintah dan mana data:

```text
Ringkas ulasan di antara tanda <ulasan>.

<ulasan>
Kopinya enak, tapi kemasannya penyok.
</ulasan>
```

Batas ini membantu, tapi **tidak cukup** untuk menahan orang jahat. Kita bahas di modul 10.

## Jangan simpan rahasia di system prompt

Pengguna yang gigih bisa memancing model membocorkannya. Jangan menaruh password atau kunci API di sana.

## Coba sendiri

[Latihan: Siapa yang bicara?](/exercises/ai02_04_system_dan_user)
