# User story dan acceptance criteria

**Intinya:** user story menjelaskan keinginan pengguna. Acceptance criteria adalah syarat supaya keinginan itu dianggap terpenuhi.

**Analogi:** user story itu "Saya mau kue ulang tahun untuk anak saya". Acceptance criteria-nya: rasa cokelat, untuk 10 orang, jadi hari Sabtu jam 9. Tanpa syarat itu, tukang kue hanya bisa menebak.

## Bentuk user story

> Sebagai **pelanggan**, saya ingin **memakai kupon** supaya **belanja jadi lebih murah**.

Tiga bagiannya: siapa, mau apa, untuk apa.

## Bentuk acceptance criteria

Banyak tim memakai pola **Given, When, Then**:

```text
Given  keranjang berisi belanja Rp200.000
When   pelanggan memasukkan kupon HEMAT10
Then   total menjadi Rp180.000
```

| Kata | Artinya |
|------|---------|
| Given | keadaan awal |
| When | yang dilakukan pengguna |
| Then | hasil yang harus terjadi |

Pola ini enak untuk QA, karena bagian **Then** langsung menjadi expected result di test case-mu.

## Satu kriteria tidak cukup

Kriteria di atas baru menjelaskan keadaan yang lancar. Tester selalu bertanya: bagaimana kalau kuponnya salah? Sudah kedaluwarsa? Dipakai dua kali? Setiap jawaban menjadi kriteria baru.

## Coba sendiri

[Latihan: Tulis Given, When, Then](/exercises/qa02_01_given_when_then)
