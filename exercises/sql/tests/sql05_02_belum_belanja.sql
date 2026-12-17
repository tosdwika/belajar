SELECT pl.nama, pl.email FROM pelanggan pl LEFT JOIN pesanan p ON p.pelanggan_id = pl.id WHERE p.id IS NULL;
