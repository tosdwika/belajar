# Mengetes website dan DevTools

**Intinya:** website yang sama bisa tampil berbeda di browser dan ukuran layar yang berbeda. Browser punya alat bawaan, DevTools, untuk mengintip apa yang terjadi di balik layar.

**Analogi:** DevTools seperti kap mesin mobil. Pengemudi biasa tidak perlu membukanya, tapi montir selalu melihat ke sana.

## Daftar cek website

- **Browser**: Chrome, Safari, Firefox, Edge. Pilih yang paling banyak dipakai pengguna.
- **Ukuran layar**: HP, tablet, laptop. Tidak boleh ada tulisan terpotong atau halaman bergeser ke samping.
- **Form**: pesan error jelas, dan isian tidak hilang saat ada yang salah.
- **Link**: tidak ada yang menuju halaman kosong.
- **Tombol Back dan Refresh**: tidak membuat pesanan ganda.

## Membuka DevTools

Tekan `F12`, atau klik kanan di halaman lalu pilih Inspect.

| Tab | Gunanya untuk QA |
|-----|------------------|
| Elements | melihat susunan halaman |
| Console | melihat pesan error, biasanya berwarna merah |
| Network | melihat permintaan ke server, status, dan lamanya |
| Application | melihat cookie dan data yang disimpan browser |

Ada juga tombol bergambar HP dan tablet untuk mencoba ukuran layar kecil. Ini hanya tiruan ukuran layarnya, jadi tetap coba di HP sungguhan sebelum rilis.

## Cara memakainya saat menemukan bug

Tombol Bayar tidak merespons? Buka Console dan Network, lalu klik lagi. Kalau di Network ada baris berstatus `500`, server-nya yang bermasalah. Lampirkan screenshot-nya di laporan. Programmer akan sangat terbantu.

## Coba sendiri

[Latihan: Buka tab yang mana?](/exercises/qa07_01_devtools)
