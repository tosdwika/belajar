CREATE TABLE ulasan (
    id INTEGER PRIMARY KEY,
    produk_id INTEGER NOT NULL REFERENCES produk (id),
    bintang INTEGER NOT NULL CHECK (bintang BETWEEN 1 AND 5),
    komentar TEXT
);

-- @cek
SELECT name AS kolom, UPPER(type) AS tipe, "notnull" AS wajib_diisi, pk AS primary_key
FROM pragma_table_info('ulasan')
ORDER BY cid;
