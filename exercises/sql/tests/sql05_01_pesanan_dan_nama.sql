SELECT p.id, p.tanggal, pl.nama FROM pesanan p JOIN pelanggan pl ON pl.id = p.pelanggan_id ORDER BY p.id;
