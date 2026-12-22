# Permintaan pertama ke model

**Intinya:** aplikasimu mengirim pesan lewat internet ke layanan model, lalu menerima jawaban. Jalurnya disebut API.

**Analogi:** memesan lewat jendela drive-thru. Kamu menyebut pesanan dengan cara tertentu, lalu makanan keluar. Kamu tidak perlu masuk ke dapur.

Contoh dengan Ollama, program gratis untuk menjalankan model di laptop sendiri:

```python
import requests

jawaban = requests.post(
    "http://localhost:11434/api/chat",
    json={
        "model": "nama-model",
        "messages": [
            {"role": "system", "content": "Kamu asisten Toko Sinau."},
            {"role": "user", "content": "Apakah ada kopi?"},
        ],
        "stream": False,
    },
    timeout=60,
)
print(jawaban.json()["message"]["content"])
```

Dibaca pelan-pelan:

| Bagian | Artinya |
|--------|---------|
| `requests.post` | mengirim permintaan |
| `http://localhost:11434` | alamat Ollama di komputermu sendiri |
| `model` | model mana yang dipakai |
| `messages` | isi obrolannya |
| `stream: False` | tunggu sampai jawaban selesai |
| `timeout=60` | menyerah setelah 60 detik |

Layanan lain punya alamat dan nama bagian yang sedikit berbeda, tapi polanya mirip: pilih model, kirim pesan, ambil jawaban.

## Kunci API

Layanan berbayar memberi **API key**, semacam kunci rumah. Siapa pun yang memegangnya bisa memakai layanan dengan uangmu.

- Simpan di environment variable atau di file `.env` yang tidak masuk Git.
- Jangan menaruhnya di kode halaman web atau aplikasi HP, karena bisa dilihat orang.
- Kalau bocor, segera matikan kunci itu dan buat yang baru.

## Coba sendiri

[Latihan: Lengkapi permintaannya](/exercises/ai03_02_permintaan_pertama)
