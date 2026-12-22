# Tujuh prinsip testing

**Intinya:** ada tujuh hal yang selalu benar dalam testing. Kalau kamu paham ini, kamu tahu apa yang bisa dan tidak bisa dijanjikan oleh testing.

| Prinsip | Bahasa sederhananya |
|---------|---------------------|
| 1. Testing menunjukkan adanya bug | Tidak menemukan bug belum tentu berarti tidak ada bug. |
| 2. Mengetes semuanya itu mustahil | Kemungkinannya terlalu banyak, jadi kita harus memilih. |
| 3. Mengetes lebih awal itu hemat | Memperbaiki rencana lebih murah daripada memperbaiki aplikasi jadi. |
| 4. Bug suka berkumpul | Sebagian besar bug biasanya ada di sebagian kecil fitur. |
| 5. Test bisa usang | Test yang sama terus lama-lama tidak menemukan bug baru. |
| 6. Testing tergantung konteks | Aplikasi bank dan game santai dites dengan cara berbeda. |
| 7. Bebas bug belum tentu berguna | Aplikasi tanpa bug tetap gagal kalau tidak dibutuhkan orang. |

## Kenapa tidak bisa mengetes semuanya

Bayangkan satu kotak isian PIN 6 angka. Kemungkinannya ada 1.000.000. Kalau satu percobaan butuh 5 detik, kamu butuh sekitar 58 hari tanpa tidur. Itu baru satu kotak.

Karena itu, tugas tester adalah **memilih sedikit test yang paling mungkin menemukan bug**. Cara memilihnya kamu pelajari di modul 4.

## Analogi untuk "bug suka berkumpul"

Kalau kamu melihat satu semut di dapur, kamu mencari di sekitar situ, karena biasanya ada sarangnya. Begitu juga bug. Kalau fitur kupon punya 3 bug, periksa fitur kupon lebih teliti.

## Coba sendiri

[Latihan: Prinsip nomor berapa?](/exercises/qa00_02_tujuh_prinsip)
