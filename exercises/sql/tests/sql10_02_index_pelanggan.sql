CREATE INDEX idx_pesanan_pelanggan ON pesanan (pelanggan_id);

-- @cek
SELECT ii.name AS kolom
FROM pragma_index_list('pesanan') AS il, pragma_index_info(il.name) AS ii
WHERE il.origin = 'c';
