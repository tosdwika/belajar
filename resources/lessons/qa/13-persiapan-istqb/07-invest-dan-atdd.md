# INVEST dan ATDD

**Intinya:** user story yang baik ditulis bersama. Lalu test-nya dibuat bersama juga, sebelum kodenya ada.

## 3C: tiga bagian user story

- **Card**: tulisannya, di kartu atau di papan digital.
- **Conversation**: obrolan yang menjelaskan maksudnya.
- **Confirmation**: acceptance criteria.

## INVEST: ciri user story yang baik

| Huruf | Artinya | Bahasa sederhananya |
|-------|---------|---------------------|
| I | Independent | bisa dikerjakan sendiri |
| N | Negotiable | masih bisa dibicarakan |
| V | Valuable | ada gunanya |
| E | Estimable | bisa diperkirakan lamanya |
| S | Small | kecil |
| T | Testable | bisa dites |

Story yang sudah siap dikerjakan memenuhi **Definition of Ready**. Story yang sudah selesai memenuhi **Definition of Done**.

## Dua cara menulis acceptance criteria

- **Berbentuk cerita**: Given-When-Then.
- **Berbentuk aturan**: daftar poin, atau tabel isian dan hasil.

## Langkah ATDD

1. **Berkumpul** (*specification workshop*): orang bisnis, programmer, dan tester membahas story. Yang belum jelas dibereskan di sini.
2. **Tulis test case** dari acceptance criteria: yang positif dulu, lalu yang negatif, lalu yang nonfungsional seperti kecepatan.
3. **Buat kodenya** sampai semua test lulus.

Test tidak boleh melebar keluar dari story, dan tidak boleh ada dua test yang memeriksa hal yang sama.

## Coba sendiri

Bayangkan kodenya belum ada. Kamu menulis test-nya lebih dulu.

[Latihan: ATDD pengembalian barang](/exercises/qa13_07_atdd_retur)
