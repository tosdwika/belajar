# Mengukur kemiripan

**Intinya:** kemiripan dua vector sering diukur dengan **cosine similarity**. Makin dekat ke 1, makin mirip arahnya.

**Analogi:** dua orang menunjuk. Kalau arahnya sama, mereka membicarakan hal yang sama, walaupun tangannya tidak sama panjang.

## Cara menghitung yang sederhana

Kalau panjang setiap vector sudah disamakan menjadi 1, cukup kalikan angka yang sejajar, lalu jumlahkan. Ini disebut **dot product**.

Pertanyaan = [1, 0]

| Dokumen | Vector | Hitungan | Skor |
|---------|--------|----------|------|
| A | [0.8, 0.6] | 1 x 0.8 + 0 x 0.6 | 0.8 |
| B | [0, 1] | 1 x 0 + 0 x 1 | 0 |

A lebih mirip, jadi A muncul lebih dulu.

## Membaca skornya

| Skor | Artinya |
|------|---------|
| mendekati 1 | arahnya hampir sama |
| sekitar 0 | tidak berhubungan |
| mendekati -1 | arahnya berlawanan |

Jangan memakai satu batas untuk semua model. Skor 0,6 bisa berarti "sangat mirip" di satu model dan "biasa saja" di model lain. Tentukan batasnya dengan mencoba data sendiri.

Di pekerjaan nyata, library atau database yang menghitung. Kamu perlu tahu artinya supaya bisa membaca hasilnya.

## Coba sendiri

[Latihan: Hitung kemiripan](/exercises/ai05_02_kemiripan)
