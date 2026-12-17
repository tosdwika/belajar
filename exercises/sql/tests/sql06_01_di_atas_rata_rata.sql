SELECT nama, harga FROM produk WHERE harga > (SELECT AVG(harga) FROM produk) ORDER BY harga DESC;
