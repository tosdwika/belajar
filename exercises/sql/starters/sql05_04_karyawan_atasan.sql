-- # Karyawan dan atasannya
--
-- Tampilkan **semua** karyawan dengan dua kolom: `karyawan` (nama karyawan) dan `atasan` (nama atasannya).
-- Hendra, pemilik toko, juga harus muncul. Atasannya dibiarkan kosong (NULL).
-- Urutkan berdasarkan `id` karyawan.
--
-- Hasil yang diharapkan: 6 baris.

SELECT k.nama AS karyawan
FROM karyawan k
ORDER BY k.id;
