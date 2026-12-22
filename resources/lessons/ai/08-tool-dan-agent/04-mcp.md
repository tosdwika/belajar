# MCP: colokan yang sama untuk semua alat

**Intinya:** MCP (Model Context Protocol) adalah aturan bersama untuk menghubungkan aplikasi AI dengan alat dan data.

**Analogi:** colokan USB-C. Dulu setiap HP punya colokan sendiri. Dengan satu bentuk, satu kabel bisa dipakai di banyak alat.

Tanpa MCP, setiap aplikasi AI membuat sambungan sendiri ke setiap layanan. Dengan MCP, satu server bisa dipakai banyak aplikasi.

## Tiga pemain

| Nama | Tugasnya |
|------|----------|
| Host | aplikasi AI yang dipakai orang, misalnya editor kode |
| Client | bagian di dalam host yang menyambung ke satu server |
| Server | program yang menyediakan alat dan data |

## Tiga hal yang disediakan server

- **Tools**: sesuatu yang bisa dilakukan, misalnya membuat pesanan.
- **Resources**: data yang bisa dibaca, misalnya daftar produk.
- **Prompts**: contoh perintah siap pakai.

Server bisa berjalan di komputermu sendiri (local) atau di internet (remote).

## Hati-hati memasang server

Memasang server MCP sama seperti memasang program. Pakai yang kamu percaya, dan periksa izin apa yang diminta. Isi yang dikirim server juga bisa berisi perintah jahat untuk model.

## Coba sendiri

[Latihan: Kenali bagian MCP](/exercises/ai08_04_mcp)
