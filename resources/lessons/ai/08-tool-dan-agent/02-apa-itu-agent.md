# Apa itu agent

**Intinya:** agent adalah model yang memakai alat berulang kali sampai tugasnya selesai. Ia memilih sendiri langkah berikutnya.

**Analogi:** naik taksi atau naik kereta. Kereta mengikuti rel yang sudah ada. Taksi memilih jalan sesuai keadaan.

| | Workflow | Agent |
|---|---|---|
| Urutan langkah | ditentukan kode | dipilih model |
| Mudah ditebak | ya | tidak selalu |
| Biaya | lebih mudah dihitung | bisa membengkak |
| Cocok untuk | tugas yang langkahnya tetap | tugas yang langkahnya berubah-ubah |

Kalau langkahnya sudah jelas, pakai workflow. Jangan memakai agent hanya karena sedang ramai dibicarakan.

## Putaran agent

1. **Pikir**: apa yang perlu dilakukan?
2. **Lakukan**: panggil alat.
3. **Lihat**: apa hasilnya?
4. Ulangi, atau berhenti kalau selesai.

Pola pikir dan lakukan ini sering disebut **ReAct**.

## Kesalahan kecil menumpuk

Misalnya setiap langkah benar 90%. Untuk tugas 3 langkah, peluang semuanya benar adalah 0,9 x 0,9 x 0,9, yaitu sekitar 73%. Untuk 10 langkah tinggal sekitar 35%. Jadi makin sedikit langkah makin baik, dan hasil penting perlu diperiksa di tengah jalan.

## Harus ada rem

Batasi jumlah langkah, waktu, dan biaya. Tanpa batas, agent yang bingung bisa berputar terus.

## Coba sendiri

[Latihan: Kapan agent berhenti?](/exercises/ai08_02_agent_berhenti)
