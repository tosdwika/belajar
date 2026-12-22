# Membaca test Playwright

**Intinya:** Playwright adalah alat gratis yang mengendalikan browser lewat kode. Isinya mirip test case yang sudah kamu kenal: buka, isi, klik, periksa.

## Contoh

```typescript
import { test, expect } from '@playwright/test';

test('masuk dengan password salah ditolak', async ({ page }) => {
  await page.goto('https://toko.example.com/masuk');
  await page.getByLabel('Email').fill('budi@example.com');
  await page.getByLabel('Password').fill('salah123');
  await page.getByRole('button', { name: 'Masuk' }).click();

  await expect(page.getByText('Email atau password salah')).toBeVisible();
});
```

| Kode | Bahasa manusianya |
|------|-------------------|
| `page.goto(...)` | buka alamat ini |
| `getByLabel('Email').fill(...)` | isi kotak berlabel Email |
| `getByRole('button', ...).click()` | klik tombol Masuk |
| `expect(...).toBeVisible()` | pastikan tulisan ini terlihat |
| `await` | tunggu sampai langkah ini selesai |

Baris `expect` adalah expected result-nya. Test tanpa `expect` hampir tidak memeriksa apa-apa.

## Memilih elemen (locator)

Pilih elemen seperti cara manusia melihatnya: dari label, nama tombol, atau tulisannya. Hindari alamat panjang seperti `div > div:nth-child(3) > button`, karena rusak begitu susunan halaman berubah.

## Mencoba di laptopmu

Kamu butuh Node.js, lalu jalankan di terminal:

```text
npm init playwright@latest
npx playwright test
npx playwright codegen
```

Perintah terakhir membuka browser dan **menuliskan kodenya** sambil kamu mengklik. Cocok untuk belajar. Alat lain yang mirip: Cypress dan Selenium.

## Coba sendiri

[Latihan: Lengkapi test Playwright](/exercises/qa10_02_baca_playwright)
