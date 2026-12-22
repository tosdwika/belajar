# Mencari kalimat yang belum jelas

**Intinya:** bug bisa ditemukan hanya dengan membaca. Kebutuhan yang kabur hampir pasti menjadi bug.

**Analogi:** ibu menyuruh "beli telur agak banyak". Kamu pulang membawa 6, padahal maksudnya 30. Tidak ada yang salah dengar. Kalimatnya yang kurang jelas.

Memeriksa tanpa menjalankan aplikasi disebut **static testing**. Yang diperiksa bisa dokumen, desain, atau kode. Kalau aplikasinya dijalankan, namanya **dynamic testing**.

## Kata yang harus membuatmu curiga

| Kalimat | Pertanyaanmu |
|---------|--------------|
| "Halaman harus **cepat**" | Berapa detik paling lama? |
| "Password harus **kuat**" | Minimal berapa karakter? Harus ada angka? |
| "Kupon berlaku untuk pembelian **di atas** 100 ribu" | Kalau tepat 100 ribu, dapat atau tidak? |
| "Pengguna bisa mengunggah foto" | Jenis file apa? Paling besar berapa MB? |

Kata seperti cepat, mudah, banyak, kuat, dan "dan sebagainya" tidak bisa dites. Minta angka atau contoh.

## Lima pertanyaan andalan

1. Batasnya berapa, dan apakah batas itu ikut dihitung?
2. Kalau isiannya kosong atau salah, apa yang terjadi?
3. Siapa yang boleh dan tidak boleh melakukannya?
4. Kalau internet putus di tengah jalan, bagaimana?
5. Kalau tombolnya ditekan dua kali, bagaimana?

Bertanya bukan tanda kamu tidak paham. Itu memang pekerjaan QA.

## Coba sendiri

[Latihan: Bisa dites atau tidak?](/exercises/qa02_02_bisa_dites)
