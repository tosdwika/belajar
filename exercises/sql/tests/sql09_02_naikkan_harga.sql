UPDATE produk
SET harga = harga * 110 / 100
WHERE kategori = 'Camilan';

-- @cek
SELECT id, nama, kategori, harga, stok FROM produk ORDER BY id;
