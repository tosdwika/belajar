# Menghitung cakupan tiap teknik

**Intinya:** cakupan (coverage) = yang sudah dites dibagi yang seharusnya dites, dikali 100%.

Yang dihitung berbeda untuk setiap teknik:

| Teknik | Yang dihitung |
|--------|---------------|
| Partisi ekuivalen | kelompok |
| Nilai batas | nilai batas dan tetangganya |
| Tabel keputusan | kolom atau aturan yang mungkin terjadi |
| Transisi status | status, atau perpindahannya |
| Statement / branch | baris kode / cabang |

## Nilai batas: 2-value dan 3-value

Aturan "1 sampai 10" punya batas 1 dan 10.

- **2-value**: batas dan tetangga di seberangnya. Jadi 0, 1, 10, 11. Ada 4 nilai.
- **3-value**: batas dan **kedua** tetangganya. Jadi 0, 1, 2, 9, 10, 11. Ada 6 nilai.

Kenapa perlu 3-value? Misalnya aturannya `x <= 10`, tapi programmer menulis `x = 10`. Nilai 10 dan 11 memberi hasil yang benar di kedua versi, jadi bug-nya lolos. Nilai **9** membongkarnya.

## Transisi status: tiga ukuran

Pakai tabel status: barisnya status, kolomnya aksi. Setiap kotak adalah satu perpindahan, dan kotak yang tidak boleh terjadi disebut **invalid transition**.

1. **All states**: setiap status pernah dikunjungi. Paling lemah.
2. **Valid transitions** (0-switch): setiap perpindahan yang boleh pernah dicoba. Paling sering dipakai.
3. **All transitions**: yang boleh **dan** yang tidak boleh. Paling kuat, dan minimal ini untuk aplikasi yang menyangkut keselamatan.

Coba satu invalid transition saja dalam satu test, supaya satu bug tidak menutupi bug lain (*defect masking*).

## Branch menang atas statement

Branch coverage 100% pasti membuat statement coverage 100%. Sebaliknya belum tentu.

## Coba sendiri

[Latihan: Hitung cakupan](/exercises/qa13_09_hitung_cakupan)
