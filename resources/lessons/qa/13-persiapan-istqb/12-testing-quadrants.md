# Testing quadrants: empat kotak

**Intinya:** quadrants membagi jenis test ke dalam empat kotak, supaya tim bisa melihat jenis mana yang belum dikerjakan.

Ada dua pertanyaan:

1. Test ini tentang **bisnis** atau tentang **teknologi**?
2. Test ini **membantu tim membuat**, atau **menilai hasil jadinya**?

| | Membantu tim membuat | Menilai hasil jadi |
|---|---|---|
| **Bisnis** | **Q2**: test fungsional, test user story, prototipe, test API | **Q3**: exploratory, usability, UAT |
| **Teknologi** | **Q1**: unit test, component integration test | **Q4**: smoke test, performa, keamanan |

**Analogi:** saat memasak, mencicipi bumbu di dapur adalah "membantu membuat". Meminta tamu menilai rasanya adalah "menilai hasil jadi".

## Manual atau otomatis?

| Kotak | Biasanya |
|-------|----------|
| Q1 | otomatis, berjalan di CI |
| Q2 | manual atau otomatis |
| Q3 | sering manual, karena butuh manusia |
| Q4 | sering otomatis dengan alat khusus |

Nomor Q1 sampai Q4 hanya nama. Tidak berarti harus dikerjakan berurutan.

Yang sering menjebak: **usability** ada di Q3, padahal termasuk nonfungsional. Test nonfungsional lainnya ada di Q4.

## Coba sendiri

[Latihan: Kotak nomor berapa?](/exercises/qa13_12_quadrants)
