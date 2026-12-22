# Proyek: mengetes fitur kupon

**Intinya:** kamu menerima satu fitur baru. Baca aturannya, pilih tekniknya, lalu tulis test yang menangkap semua bug.

## Tugas dari product owner

> Sebagai pelanggan, saya ingin memakai kupon HEMAT10 supaya belanja lebih murah.
>
> - Kupon memotong 10% untuk belanja **100000 atau lebih**.
> - Potongan paling besar 50000. Jadi untuk belanja **di atas 500000**, potongannya selalu 50000.
> - Kupon kedaluwarsa tidak memotong apa pun.
> - Tanpa kupon, tidak ada potongan.

## Cara berpikirnya

1. **Cari syaratnya.** Ada dua: keadaan kupon dan total belanja. Berarti cocok memakai tabel keputusan.
2. **Cari kelompoknya.** Total belanja punya tiga kelompok: di bawah 100000, dari 100000 sampai 500000, dan di atas 500000.
3. **Cari batasnya.** Ada di 100000 dan 500000.
4. **Gabungkan**, lalu buang test yang tidak menambah informasi.

## Pertanyaan yang seharusnya kamu ajukan

Aturan di atas masih punya lubang. Contohnya: apakah ongkir ikut dihitung dalam total? Apakah kupon bisa dipakai lagi setelah pesanan dibatalkan? Di kantor, tanyakan hal seperti ini **sebelum** menulis test.

## Coba sendiri

[Latihan: Proyek kupon](/exercises/qa12_01_proyek_kupon)
